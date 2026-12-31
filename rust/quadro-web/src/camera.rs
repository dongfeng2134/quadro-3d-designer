use glam::{Mat4, Vec2, Vec3};

pub const FOV_Y: f32 = 50.0_f32 * std::f32::consts::PI / 180.0;

#[derive(Clone, Copy, Debug)]
pub struct Camera {
    pub target: Vec3,
    pub distance: f32,
    pub yaw: f32,
    pub pitch: f32,
}

impl Default for Camera {
    fn default() -> Self {
        let distance = (2.0_f32 * 2.0 + 1.5_f32 * 1.5 + 2.0_f32 * 2.0).sqrt();
        Self {
            target: Vec3::ZERO,
            distance,
            yaw: 45.0_f32.to_radians(),
            pitch: (1.5_f32 / distance).asin(),
        }
    }
}

impl Camera {
    fn eye_offset(self) -> Vec3 {
        let horizontal = self.pitch.cos();
        Vec3::new(
            horizontal * self.yaw.sin(),
            self.pitch.sin(),
            horizontal * self.yaw.cos(),
        ) * self.distance
    }

    pub fn eye(self) -> Vec3 {
        self.target + self.eye_offset()
    }

    pub fn matrix(self, size: Vec2) -> Mat4 {
        let aspect = (size.x / size.y.max(1.0)).max(0.01);
        let eye = self.eye();
        let forward = (self.target - eye).normalize_or_zero();
        let right = forward.cross(Vec3::Y).normalize_or_zero();
        let up = right.cross(forward).normalize_or_zero();
        let back = -forward;
        let view = Mat4::from_cols(
            glam::Vec4::new(right.x, up.x, back.x, 0.0),
            glam::Vec4::new(right.y, up.y, back.y, 0.0),
            glam::Vec4::new(right.z, up.z, back.z, 0.0),
            glam::Vec4::new(-right.dot(eye), -up.dot(eye), -back.dot(eye), 1.0),
        );
        let projection = glam::camera::rh::proj::directx::perspective(FOV_Y, aspect, 0.1, 2000.0);
        projection * view
    }

    pub fn orbit(&mut self, delta: Vec2) {
        self.yaw -= delta.x * 0.008;
        self.pitch = (self.pitch + delta.y * 0.008).clamp(-1.45, 1.45);
    }

    pub fn pan(&mut self, delta: Vec2) {
        let forward = -self.eye_offset().normalize_or_zero();
        let right = forward.cross(Vec3::Y).normalize_or_zero();
        let up = right.cross(forward).normalize_or_zero();
        let scale = self.distance * 0.0015;
        self.target += -right * delta.x * scale + up * delta.y * scale;
    }

    pub fn zoom(&mut self, delta: f32) {
        self.distance = (self.distance * (delta * 0.0012).exp()).clamp(0.15, 30.0);
    }

    /// Apply a multiplicative zoom factor. Values below one zoom out and
    /// values above one zoom in, matching the browser zoom controls.
    pub fn zoom_by(&mut self, factor: f32) {
        if factor.is_finite() && factor > 0.0 {
            self.distance = (self.distance / factor).clamp(0.15, 30.0);
        }
    }

    pub fn set_target(&mut self, target: Vec3) {
        self.target = target;
    }

    /// Three.js GizmoHelper turns the main camera's inverse rotation into a
    /// 40-pixel orthographic gizmo. Return the unscaled screen-space image of
    /// one world-space axis for that transform.
    pub fn axis_direction(self, axis: Vec3) -> Vec2 {
        let forward = (self.target - self.eye()).normalize_or_zero();
        let right = forward.cross(Vec3::Y).normalize_or_zero();
        let up = right.cross(forward).normalize_or_zero();
        Vec2::new(axis.dot(right), -axis.dot(up))
    }

    pub fn ray(self, pointer: egui::Pos2, rect: egui::Rect) -> Ray {
        let matrix = self.matrix(Vec2::new(rect.width(), rect.height()));
        let inverse = matrix.inverse();
        let normalized = Vec2::new(
            (pointer.x - rect.min.x) / rect.width(),
            (pointer.y - rect.min.y) / rect.height(),
        );
        let near = inverse.project_point3(Vec3::new(
            normalized.x * 2.0 - 1.0,
            1.0 - normalized.y * 2.0,
            0.0,
        ));
        let far = inverse.project_point3(Vec3::new(
            normalized.x * 2.0 - 1.0,
            1.0 - normalized.y * 2.0,
            1.0,
        ));
        Ray {
            origin: near,
            direction: (far - near).normalize_or_zero(),
        }
    }

    pub fn project(self, point: Vec3, rect: egui::Rect) -> Option<egui::Pos2> {
        let matrix = self.matrix(Vec2::new(rect.width(), rect.height()));
        let clip = matrix * point.extend(1.0);
        if clip.w <= 0.0 {
            return None;
        }
        let projected = clip.truncate() / clip.w;
        if !(-1.0..=1.0).contains(&projected.z) {
            return None;
        }
        Some(egui::pos2(
            rect.min.x + (projected.x + 1.0) * rect.width() * 0.5,
            rect.min.y + (1.0 - projected.y) * rect.height() * 0.5,
        ))
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Ray {
    pub origin: Vec3,
    pub direction: Vec3,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_eye_matches_the_three_camera_position() {
        let eye = Camera::default().eye();
        assert!((eye - Vec3::new(2.0, 1.5, 2.0)).length() < 1e-6, "{eye:?}");
    }

    #[test]
    fn target_projects_to_viewport_center() {
        let camera = Camera::default();
        let projected = camera
            .matrix(Vec2::new(800.0, 600.0))
            .project_point3(camera.target);
        assert!(projected.truncate().length() < 0.0001, "{projected:?}");
        assert!((0.0..=1.0).contains(&projected.z));
    }

    #[test]
    fn orbit_preserves_target_and_distance() {
        let mut camera = Camera::default();
        let distance = camera.eye().distance(camera.target);
        camera.orbit(Vec2::new(120.0, -45.0));
        assert!((camera.eye().distance(camera.target) - distance).abs() < 0.0001);
    }

    #[test]
    fn zoom_changes_distance_without_moving_target() {
        let mut camera = Camera::default();
        let target = camera.target;
        camera.zoom(80.0);
        assert_eq!(camera.target, target);
        assert!(camera.distance > 2.4);
    }

    #[test]
    fn multiplicative_zoom_moves_toward_or_away_from_target() {
        let mut camera = Camera::default();
        let distance = camera.distance;
        camera.zoom_by(1.0 / 0.93);
        assert!(camera.distance < distance);
        camera.zoom_by(0.93);
        assert!((camera.distance - distance).abs() < 0.0001);
    }

    #[test]
    fn pan_moves_target_preserving_distance() {
        let mut camera = Camera::default();
        let target = camera.target;
        let distance = camera.distance;
        camera.pan(Vec2::new(40.0, -20.0));
        assert_ne!(camera.target, target);
        assert_eq!(camera.distance, distance);
        assert!((camera.eye().distance(camera.target) - distance).abs() < 0.0001);
    }
}
