use crate::model::{BridgeView, DesignView, PanelView, QDF_SCALE, SlideView, TubeView, color_rgba};
use bytemuck::{Pod, Zeroable};
use glam::{Vec2, Vec3};
use std::collections::HashMap;
use std::f32::consts::{FRAC_PI_2, PI};

const TUBE_RADIUS: f32 = 0.025;
const SIDES: usize = 12;
const CAP_LENGTH: f32 = 0.025;
const PANEL_THICKNESS: f32 = 0.003;
const PANEL_RADIUS: f32 = 0.025;

#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub struct Vertex {
    pub position: [f32; 3],
    pub color: [f32; 3],
    pub normal: [f32; 3],
    pub material: [f32; 2],
    pub emissive: [f32; 3],
}

impl Vertex {
    fn new(position: Vec3, color: [f32; 3]) -> Self {
        Self::with_normal(position, color, Vec3::Y)
    }

    fn with_normal(position: Vec3, color: [f32; 3], normal: Vec3) -> Self {
        Self {
            position: position.to_array(),
            color,
            normal: normal.to_array(),
            material: [0.3, 0.4],
            emissive: [0.0; 3],
        }
    }
}

#[derive(Clone)]
pub struct SceneMesh {
    pub vertices: Vec<Vertex>,
}

#[derive(Clone)]
pub struct ArrowMeshSpec {
    pub origin: Vec3,
    pub direction: Vec3,
    pub color: [f32; 3],
    pub scale: f32,
    pub hovered: bool,
}

pub struct SceneEmphasis<'a> {
    pub selected: &'a [String],
    pub highlighted: &'a [String],
    pub hovered: Option<&'a str>,
    pub panel_first: Option<&'a str>,
    pub slide_first: Option<&'a str>,
    pub bridge_first: Option<&'a str>,
    pub camera_eye: Vec3,
    pub arrows: &'a [ArrowMeshSpec],
}

impl SceneMesh {
    #[cfg(test)]
    pub fn from_design(
        design: &DesignView,
        selected: &[String],
        highlighted: &[String],
        revision: u64,
    ) -> Self {
        Self::from_design_with(
            design,
            SceneEmphasis {
                selected,
                highlighted,
                hovered: None,
                panel_first: None,
                slide_first: None,
                bridge_first: None,
                camera_eye: Vec3::new(2.0, 1.5, 2.0),
                arrows: &[],
            },
            revision,
        )
    }

    pub fn from_design_with(
        design: &DesignView,
        emphasis: SceneEmphasis<'_>,
        _revision: u64,
    ) -> Self {
        let SceneEmphasis {
            selected,
            highlighted,
            hovered,
            panel_first,
            slide_first,
            bridge_first,
            camera_eye,
            arrows,
        } = emphasis;
        let mut vertices =
            Vec::with_capacity(estimated_vertex_capacity(design, camera_eye, arrows.len()));
        let is_selected = |id: &str| selected.iter().any(|item| item == id);
        let is_highlighted = |id: &str| highlighted.iter().any(|item| item == id);
        let is_hovered = |id: &str| hovered == Some(id);
        let is_pending = |id: &str| {
            panel_first == Some(id) || slide_first == Some(id) || bridge_first == Some(id)
        };
        let tube_by_id = design
            .tubes
            .iter()
            .map(|tube| (tube.id.as_str(), tube))
            .collect::<HashMap<_, _>>();

        for tube in &design.tubes {
            let start = vertices.len();
            if !tube.visible {
                continue;
            }
            let mut color = tube_color(&tube.color);
            if is_selected(&tube.id) || is_pending(&tube.id) {
                color = [1.0, 1.0, 1.0];
            } else if is_highlighted(&tube.id) {
                color = [0.96, 0.62, 0.04];
            } else if is_hovered(&tube.id) {
                color = mix_color(color, [1.0, 1.0, 1.0], 0.32);
            }
            push_tube(&mut vertices, tube, color, camera_eye);
            // Effective lobe after Three's city PMREM reflection on 0.4 roughness.
            set_material(&mut vertices[start..], [0.3, 0.508]);
        }

        for connector in &design.connectors {
            let sphere_start = vertices.len();
            if !connector.visible {
                continue;
            }
            let highlight = [102.0 / 255.0, 187.0 / 255.0, 1.0];
            let amber = [245.0 / 255.0, 158.0 / 255.0, 11.0 / 255.0];
            let (color, emissive, cap_color, cap_emissive) = if is_selected(&connector.id) {
                (
                    highlight,
                    srgb_emissive(highlight, 0.6),
                    highlight,
                    srgb_emissive(highlight, 0.4),
                )
            } else if is_highlighted(&connector.id) {
                (
                    amber,
                    srgb_emissive(amber, 0.75),
                    amber,
                    srgb_emissive(amber, 0.4),
                )
            } else if is_hovered(&connector.id) {
                (
                    [85.0 / 255.0; 3],
                    srgb_emissive([1.0; 3], 0.4),
                    highlight,
                    srgb_emissive(highlight, 0.4),
                )
            } else {
                ([34.0 / 255.0; 3], [0.0; 3], [34.0 / 255.0; 3], [0.0; 3])
            };
            let center = qdf_point(connector.position);
            let segments = lod_segments(camera_eye, center);
            push_sphere(&mut vertices, center, TUBE_RADIUS, color, segments);
            // Three's city environment widens the source's roughness-0.3
            // reflection; 0.46 matches the effective lobe without a PMREM.
            set_material(&mut vertices[sphere_start..], [0.5, 0.46]);
            set_emissive(&mut vertices[sphere_start..], emissive);
            let cap_start = vertices.len();
            push_connector_caps(
                &mut vertices,
                connector.position,
                &design.tubes,
                cap_color,
                segments,
            );
            set_material(&mut vertices[cap_start..], [0.3, 0.4]);
            set_emissive(&mut vertices[cap_start..], cap_emissive);
        }

        for arrow in arrows {
            let start = vertices.len();
            push_direction_arrow(
                &mut vertices,
                arrow.origin,
                arrow.direction,
                arrow.color,
                arrow.scale,
            );
            set_material(&mut vertices[start..], [0.0, 1.0]);
            if arrow.hovered {
                set_emissive(&mut vertices[start..], srgb_emissive(arrow.color, 0.8));
            }
        }

        for corner in &design.corners {
            let start = vertices.len();
            let mut color = [34.0 / 255.0; 3];
            if is_selected(&corner.id) {
                color = [0.25, 0.72, 1.0];
            } else if is_highlighted(&corner.id) {
                color = [0.96, 0.62, 0.04];
            } else if is_hovered(&corner.id) {
                color = [0.35, 0.35, 0.35];
            }
            push_cylinder_segments(
                &mut vertices,
                qdf_point(corner.joint_pos),
                qdf_point(corner.socket_pos),
                TUBE_RADIUS,
                color,
                16,
            );
            set_material(&mut vertices[start..], [0.4, 0.4]);
        }

        for panel in &design.panels {
            let start = vertices.len();
            push_panel(
                &mut vertices,
                panel,
                is_selected(&panel.id),
                is_highlighted(&panel.id),
                is_hovered(&panel.id),
            );
            let material = match panel.material.as_deref().unwrap_or("solid") {
                "glass" => [0.95, 0.02],
                "mirror" => [1.0, 0.02],
                "climb" => [0.05, 0.8],
                "net" => [0.0, 0.9],
                _ => [0.05, 0.7],
            };
            set_material(&mut vertices[start..], material);
        }

        for slide in &design.slides {
            let start = vertices.len();
            push_slide(
                &mut vertices,
                slide,
                &tube_by_id,
                is_selected(&slide.id),
                is_highlighted(&slide.id),
                is_hovered(&slide.id),
            );
            set_material(&mut vertices[start..], [0.15, 0.35]);
        }

        for bridge in &design.bridges {
            let start = vertices.len();
            push_bridge(
                &mut vertices,
                bridge,
                &tube_by_id,
                is_selected(&bridge.id),
                is_highlighted(&bridge.id),
                is_hovered(&bridge.id),
            );
            set_material(&mut vertices[start..], [0.1, 0.8]);
        }

        Self { vertices }
    }

    #[cfg(test)]
    pub fn placeholder() -> Self {
        let mut vertices = Vec::new();
        let red = [0.898, 0.243, 0.243];
        let green = [0.220, 0.631, 0.412];
        let blue = [0.192, 0.510, 0.808];
        let connector = [0.12, 0.12, 0.12];

        push_cylinder(
            &mut vertices,
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(0.4, 0.0, 0.0),
            TUBE_RADIUS,
            red,
        );
        push_cylinder(
            &mut vertices,
            Vec3::new(0.4, 0.0, 0.0),
            Vec3::new(0.4, 0.4, 0.0),
            TUBE_RADIUS,
            green,
        );
        push_cylinder(
            &mut vertices,
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, 0.4),
            TUBE_RADIUS,
            blue,
        );
        for position in [
            Vec3::ZERO,
            Vec3::new(0.4, 0.0, 0.0),
            Vec3::new(0.4, 0.4, 0.0),
            Vec3::new(0.0, 0.0, 0.4),
        ] {
            push_octahedron(&mut vertices, position, 0.028, connector);
        }

        Self { vertices }
    }
}

fn rgb(color: &str) -> [f32; 3] {
    let value = color_rgba(color);
    [value[0], value[1], value[2]]
}

#[derive(Clone, Copy)]
struct SurfaceFrame {
    origin: Vec3,
    x_axis: Vec3,
    y_axis: Vec3,
    normal: Vec3,
}

impl SurfaceFrame {
    fn point(self, x: f32, y: f32, z: f32) -> Vec3 {
        self.origin + self.x_axis * x + self.y_axis * y + self.normal * z
    }
}

#[derive(Clone, Copy)]
struct PlateColors {
    front: [f32; 3],
    back: [f32; 3],
    edge: [f32; 3],
}

fn mix_color(a: [f32; 3], b: [f32; 3], amount: f32) -> [f32; 3] {
    [
        a[0] + (b[0] - a[0]) * amount,
        a[1] + (b[1] - a[1]) * amount,
        a[2] + (b[2] - a[2]) * amount,
    ]
}

fn set_material(vertices: &mut [Vertex], material: [f32; 2]) {
    for vertex in vertices {
        vertex.material = material;
    }
}

fn set_emissive(vertices: &mut [Vertex], emissive: [f32; 3]) {
    for vertex in vertices {
        vertex.emissive = emissive;
    }
}

fn srgb_emissive(color: [f32; 3], intensity: f32) -> [f32; 3] {
    color.map(|channel| {
        let linear = if channel <= 0.04045 {
            channel / 12.92
        } else {
            ((channel + 0.055) / 1.055).powf(2.4)
        };
        linear * intensity
    })
}

fn state_color(
    base: [f32; 3],
    selected: bool,
    highlighted: bool,
    hovered: bool,
    selected_color: [f32; 3],
) -> [f32; 3] {
    if selected {
        selected_color
    } else if highlighted {
        [0.96, 0.62, 0.04]
    } else if hovered {
        mix_color(base, [1.0, 1.0, 1.0], 0.32)
    } else {
        base
    }
}

fn normalize3(vector: [f64; 3]) -> Vec3 {
    Vec3::new(vector[0] as f32, vector[1] as f32, vector[2] as f32).normalize_or_zero()
}

fn point_key(point: [f64; 3]) -> [i64; 3] {
    [
        point[0].round() as i64,
        point[1].round() as i64,
        point[2].round() as i64,
    ]
}

fn lod_segments(camera_eye: Vec3, point: Vec3) -> usize {
    let distance = camera_eye.distance(point);
    if distance < 0.3 {
        32
    } else if distance < 1.0 {
        24
    } else if distance < 3.0 {
        16
    } else {
        8
    }
}

fn estimated_vertex_capacity(design: &DesignView, camera_eye: Vec3, arrow_count: usize) -> usize {
    let mut capacity = 0_usize;
    for tube in &design.tubes {
        if !tube.visible {
            continue;
        }
        if tube.curved.unwrap_or(false) && tube.curve_end.is_some() {
            capacity += 24 * 12 * lod_segments(camera_eye, Vec3::ZERO);
        } else {
            let start = qdf_point(tube.position);
            let end = qdf_point(tube.far_point());
            if start.distance(end) >= 0.001 {
                capacity += 12 * lod_segments(camera_eye, (start + end) * 0.5);
            }
        }
    }
    for connector in &design.connectors {
        if !connector.visible {
            continue;
        }
        let center = qdf_point(connector.position);
        let segments = lod_segments(camera_eye, center);
        capacity += 6 * segments * (segments - 1);
        let connector_key = point_key(connector.position);
        let caps = design
            .tubes
            .iter()
            .map(|tube| {
                usize::from(point_key(tube.position) == connector_key)
                    + usize::from(point_key(tube.far_point()) == connector_key)
            })
            .sum::<usize>();
        capacity += caps * 12 * segments;
    }
    capacity += design.corners.len() * 16 * 12;
    capacity += (design.panels.len() + design.bridges.len()) * 512;
    capacity + arrow_count * 144
}

fn push_connector_caps(
    vertices: &mut Vec<Vertex>,
    connector: [f64; 3],
    tubes: &[TubeView],
    color: [f32; 3],
    segments: usize,
) {
    let connector_key = point_key(connector);
    let center = qdf_point(connector);
    for tube in tubes {
        let start_key = point_key(tube.position);
        let end_key = point_key(tube.far_point());
        if start_key == connector_key {
            let direction = if tube.curved.unwrap_or(false) {
                normalize3([tube.direction[0], tube.direction[1], tube.direction[2]])
            } else {
                (qdf_point(tube.far_point()) - qdf_point(tube.position)).normalize_or_zero()
            };
            push_cylinder_segments(
                vertices,
                center,
                center + direction * CAP_LENGTH,
                TUBE_RADIUS,
                color,
                segments,
            );
        }
        if end_key == connector_key {
            let direction = if tube.curved.unwrap_or(false) {
                tube.curve_end.map(normalize3).unwrap_or(Vec3::ZERO)
            } else {
                (qdf_point(tube.position) - qdf_point(tube.far_point())).normalize_or_zero()
            };
            push_cylinder_segments(
                vertices,
                center,
                center + direction * CAP_LENGTH,
                TUBE_RADIUS,
                color,
                segments,
            );
        }
    }
}

fn panel_basis(panel: &PanelView) -> Option<(SurfaceFrame, f32, f32)> {
    let corners = panel.corners.map(qdf_point);
    let edge_x = corners[1] - corners[0];
    let edge_y = corners[3] - corners[0];
    let width = edge_x.length();
    let height = edge_y.length();
    if width < 0.001 || height < 0.001 {
        return None;
    }
    let x_axis = edge_x / width;
    let y_axis = edge_y / height;
    let normal = edge_x.cross(edge_y).normalize_or_zero();
    if normal.length_squared() < 0.5 {
        return None;
    }
    let sign = if panel.normal_flip.unwrap_or(false) {
        -1.0
    } else {
        1.0
    };
    let origin = corners[0] + normal * (CAP_LENGTH * sign);
    Some((
        SurfaceFrame {
            origin,
            x_axis,
            y_axis,
            normal,
        },
        width,
        height,
    ))
}

fn rounded_rectangle(width: f32, height: f32, radius: f32) -> Vec<Vec2> {
    let radius = radius.min(width * 0.45).min(height * 0.45);
    let mut points = Vec::with_capacity(20);
    let corners = [
        (width - radius, radius, -FRAC_PI_2),
        (width - radius, height - radius, 0.0),
        (radius, height - radius, FRAC_PI_2),
        (radius, radius, PI),
    ];
    for (center_x, center_y, start) in corners {
        for step in 0..=4 {
            let angle = start + step as f32 / 4.0 * FRAC_PI_2;
            points.push(Vec2::new(
                center_x + radius * angle.cos(),
                center_y + radius * angle.sin(),
            ));
        }
    }
    points
}

fn push_plate(
    vertices: &mut Vec<Vertex>,
    frame: SurfaceFrame,
    shape: &[Vec2],
    center: Vec2,
    depth: f32,
    colors: PlateColors,
) {
    if shape.len() < 3 {
        return;
    }
    let front = SurfaceFrame {
        origin: frame.origin + frame.normal * depth,
        ..frame
    };
    let world = |point: Vec2, plane: SurfaceFrame| {
        plane.origin + plane.x_axis * point.x + plane.y_axis * point.y
    };
    let front_center = world(center, front);
    let back_center = world(center, frame);
    for index in 0..shape.len() {
        let next = (index + 1) % shape.len();
        let front_a = world(shape[index], front);
        let front_b = world(shape[next], front);
        let back_a = world(shape[index], frame);
        let back_b = world(shape[next], frame);
        push_triangle_both(vertices, front_center, front_a, front_b, colors.front);
        push_triangle_both(vertices, back_center, back_a, back_b, colors.back);
        push_quad_both(vertices, back_a, back_b, front_b, front_a, colors.edge);
    }
}

fn push_plate_edges(
    vertices: &mut Vec<Vertex>,
    frame: SurfaceFrame,
    shape: &[Vec2],
    depth: f32,
    color: [f32; 3],
) {
    for index in 0..shape.len() {
        let next = (index + 1) % shape.len();
        let back_a = frame.point(shape[index].x, shape[index].y, 0.0);
        let back_b = frame.point(shape[next].x, shape[next].y, 0.0);
        let front_a = frame.point(shape[index].x, shape[index].y, depth);
        let front_b = frame.point(shape[next].x, shape[next].y, depth);
        push_quad_both(vertices, back_a, back_b, front_b, front_a, color);
    }
}

fn panel_surface_color(
    panel: &PanelView,
    selected: bool,
    highlighted: bool,
    hovered: bool,
) -> [f32; 3] {
    let base = rgb(&panel.color);
    match panel.material.as_deref().unwrap_or("solid") {
        "glass" => state_color(
            mix_color(base, [0.68, 0.86, 1.0], 0.65),
            selected,
            highlighted,
            hovered,
            [1.0, 1.0, 1.0],
        ),
        "mirror" => state_color(
            mix_color(base, [0.72, 0.85, 0.96], 0.58),
            selected,
            highlighted,
            hovered,
            [1.0, 1.0, 1.0],
        ),
        "rainbow" => state_color(
            [1.0, 1.0, 1.0],
            selected,
            highlighted,
            hovered,
            [1.0, 1.0, 1.0],
        ),
        _ => state_color(base, selected, highlighted, hovered, [1.0, 1.0, 1.0]),
    }
}

fn push_panel(
    vertices: &mut Vec<Vertex>,
    panel: &PanelView,
    selected: bool,
    highlighted: bool,
    hovered: bool,
) {
    let Some((frame, width, height)) = panel_basis(panel) else {
        return;
    };
    let shape = rounded_rectangle(width, height, PANEL_RADIUS);
    let center = Vec2::new(width * 0.5, height * 0.5);
    let material = panel.material.as_deref().unwrap_or("solid");
    let front_color = panel_surface_color(panel, selected, highlighted, hovered);

    match material {
        "net" => {
            push_net_panel(vertices, frame, width, height);
        }
        "climb" => {
            push_plate(
                vertices,
                frame,
                &shape,
                center,
                PANEL_THICKNESS * 2.0,
                PlateColors {
                    front: front_color,
                    back: front_color,
                    edge: front_color,
                },
            );
            push_climb_grips(
                vertices,
                frame,
                width,
                height,
                panel.normal_flip.unwrap_or(false),
            );
        }
        "rainbow" => {
            push_rainbow_stripes(
                vertices,
                frame,
                width,
                height,
                panel.rainbow_vertical.unwrap_or(false),
                [selected, highlighted, hovered],
            );
            push_plate_edges(
                vertices,
                frame,
                &shape,
                PANEL_THICKNESS,
                [0.220, 0.631, 0.412],
            );
        }
        "trampoline" => {
            push_trampoline_panel(
                vertices,
                frame,
                width,
                height,
                state_color(
                    [0.1, 0.1, 0.1],
                    selected,
                    highlighted,
                    hovered,
                    [1.0, 1.0, 1.0],
                ),
            );
        }
        _ => {
            push_plate(
                vertices,
                frame,
                &shape,
                center,
                PANEL_THICKNESS,
                PlateColors {
                    front: front_color,
                    back: front_color,
                    edge: front_color,
                },
            );
        }
    }
}

fn seeded(a: f32, b: f32) -> f32 {
    ((a * 127.1 + b * 311.7).sin() * 0.5 + 0.5).clamp(0.0, 1.0)
}

fn push_net_panel(vertices: &mut Vec<Vertex>, frame: SurfaceFrame, width: f32, height: f32) {
    let spacing = 0.1;
    let color = [0.1, 0.1, 0.1];
    let mut y = spacing;
    while y < height {
        let steps = ((width / 0.008).round() as usize).clamp(4, 96);
        let points = (0..=steps)
            .map(|step| {
                let t = step as f32 / steps as f32;
                let sag = (t * PI).sin() * 0.004 * (0.6 + 0.4 * seeded(y * 100.0, step as f32));
                let wobble = (seeded(y * 73.0, step as f32 * 37.0) - 0.5) * 0.001;
                frame.point(width * t, y + wobble, -sag)
            })
            .collect::<Vec<_>>();
        push_curve_tube(vertices, &points, 0.0015, color, 4);
        y += spacing;
    }
    let mut x = spacing;
    while x < width {
        let steps = ((height / 0.008).round() as usize).clamp(4, 96);
        let points = (0..=steps)
            .map(|step| {
                let t = step as f32 / steps as f32;
                let sag = (t * PI).sin() * 0.004 * (0.6 + 0.4 * seeded(x * 100.0, step as f32));
                let wobble = (seeded(x * 59.0, step as f32 * 43.0) - 0.5) * 0.001;
                frame.point(x + wobble, height * t, -sag)
            })
            .collect::<Vec<_>>();
        push_curve_tube(vertices, &points, 0.0015, color, 4);
        x += spacing;
    }
}

fn push_climb_grips(
    vertices: &mut Vec<Vertex>,
    frame: SurfaceFrame,
    width: f32,
    height: f32,
    flipped: bool,
) {
    let count = ((width * height * 22.0).round() as usize).clamp(2, 24);
    let margin = 0.04;
    let inner_width = (width - margin * 2.0).max(0.01);
    let inner_height = (height - margin * 2.0).max(0.01);
    let seed = width * 1000.0 + height * 100.0;
    let mut y_slots = (0..count).collect::<Vec<_>>();
    for index in (1..count).rev() {
        let random = seeded(seed + index as f32, 7.0);
        let swap = ((random * (index + 1) as f32).floor() as usize).min(index);
        y_slots.swap(index, swap);
    }
    let colors = [
        [0.898, 0.243, 0.243],
        [0.192, 0.510, 0.808],
        [0.220, 0.631, 0.412],
        [0.925, 0.788, 0.294],
        [0.929, 0.537, 0.212],
    ];
    let z = if flipped {
        -0.008
    } else {
        PANEL_THICKNESS * 2.0 + 0.008
    };
    for index in 0..count {
        let x =
            margin + (index as f32 + seeded(seed, index as f32 * 3.0)) / count as f32 * inner_width;
        let y = margin
            + (y_slots[index] as f32 + seeded(seed, index as f32 * 3.0 + 1.0)) / count as f32
                * inner_height;
        let position = frame.point(x, y, z);
        push_sphere(vertices, position, 0.019, colors[index % colors.len()], 8);
    }
}

fn push_rainbow_stripes(
    vertices: &mut Vec<Vertex>,
    frame: SurfaceFrame,
    width: f32,
    height: f32,
    vertical: bool,
    state: [bool; 3],
) {
    let [selected, highlighted, hovered] = state;
    let palette = [
        [0.898, 0.243, 0.243],
        [0.929, 0.537, 0.212],
        [0.925, 0.788, 0.294],
        [0.220, 0.631, 0.412],
        [0.192, 0.510, 0.808],
        [0.502, 0.353, 0.835],
    ];
    let palette_color = |index: usize| {
        let base = palette[index];
        if selected {
            [1.0, 1.0, 1.0]
        } else if highlighted {
            [0.96, 0.62, 0.04]
        } else if hovered {
            mix_color(base, [1.0, 1.0, 1.0], 0.32)
        } else {
            base
        }
    };
    // CanvasTexture repeats twice around center=(0.5, 0.5), which applies
    // v' = 2 * uv.y - 0.5 on top of ExtrudeGeometry's metre UVs. Each canvas
    // colour band occupies half of its 1/6-cycle slot; flipY reverses it.
    let bands: [(f32, f32, [f32; 3]); 6] = [
        (11.0 / 12.0, 1.0, palette_color(0)),
        (3.0 / 4.0, 5.0 / 6.0, palette_color(1)),
        (7.0 / 12.0, 2.0 / 3.0, palette_color(2)),
        (5.0 / 12.0, 1.0 / 2.0, palette_color(3)),
        (1.0 / 4.0, 1.0 / 3.0, palette_color(4)),
        (1.0 / 12.0, 1.0 / 6.0, palette_color(5)),
    ];
    for (texture_start, texture_end, color) in bands {
        let (mut start_v, mut end_v) = (texture_start, texture_end);
        if start_v >= 0.5 {
            start_v -= 1.0;
            end_v -= 1.0;
        }
        let start = (start_v + 0.5) * 0.5;
        let end = (end_v + 0.5) * 0.5;
        let (x0, x1, y0, y1) = if vertical {
            let start = start.min(width);
            let end = end.min(width);
            if start >= width {
                continue;
            }
            (start, end, 0.0, height)
        } else {
            let start = start.min(height);
            let end = end.min(height);
            if start >= height {
                continue;
            }
            (0.0, width, start, end)
        };
        for plane in [PANEL_THICKNESS, 0.0] {
            let a = frame.point(x0, y0, plane);
            let b = frame.point(x1, y0, plane);
            let c = frame.point(x1, y1, plane);
            let d = frame.point(x0, y1, plane);
            push_quad_both(vertices, a, b, c, d, color);
        }
    }
}

fn push_trampoline_panel(
    vertices: &mut Vec<Vertex>,
    frame: SurfaceFrame,
    width: f32,
    height: f32,
    color: [f32; 3],
) {
    let border = 0.05;
    if width <= border * 2.0 || height <= border * 2.0 {
        return;
    }
    let center_origin = frame.origin + frame.x_axis * border + frame.y_axis * border;
    let center_width = width - border * 2.0;
    let center_height = height - border * 2.0;
    let shape = rounded_rectangle(center_width, center_height, 0.005);
    push_plate(
        vertices,
        SurfaceFrame {
            origin: center_origin,
            ..frame
        },
        &shape,
        Vec2::new(center_width * 0.5, center_height * 0.5),
        0.002,
        PlateColors {
            front: color,
            back: color,
            edge: color,
        },
    );

    let lace_color = [0.1, 0.1, 0.1];
    let spacing = 0.07;
    let z = PANEL_THICKNESS * 0.5;
    let mut x = border;
    while x <= width - border + 0.0001 {
        push_cylinder(
            vertices,
            frame.point(x, 0.0, z),
            frame.point(x, border, z),
            0.0018,
            lace_color,
        );
        push_cylinder(
            vertices,
            frame.point(x, height - border, z),
            frame.point(x, height, z),
            0.0018,
            lace_color,
        );
        x += spacing;
    }
    let mut y = border;
    while y <= height - border + 0.0001 {
        push_cylinder(
            vertices,
            frame.point(0.0, y, z),
            frame.point(border, y, z),
            0.0018,
            lace_color,
        );
        push_cylinder(
            vertices,
            frame.point(width - border, y, z),
            frame.point(width, y, z),
            0.0018,
            lace_color,
        );
        y += spacing;
    }
}

fn push_slide(
    vertices: &mut Vec<Vertex>,
    slide: &SlideView,
    tube_by_id: &HashMap<&str, &TubeView>,
    selected: bool,
    highlighted: bool,
    hovered: bool,
) {
    let Some(top) = tube_by_id.get(slide.top_tube_id.as_str()) else {
        return;
    };
    let Some(handle) = tube_by_id.get(slide.handle_tube_id.as_str()) else {
        return;
    };
    let top_start = qdf_point(top.position);
    let top_end = qdf_point(top.far_point());
    let top_width_vector = top_end - top_start;
    let width = top_width_vector.length();
    if width < 0.05 {
        return;
    }
    let width_dir = top_width_vector / width;
    let top_center = (top_start + top_end) * 0.5;
    let handle_start = qdf_point(handle.position);
    let handle_end = qdf_point(handle.far_point());
    let handle_top = if handle_start.y > handle_end.y {
        handle_start
    } else {
        handle_end
    };
    let mut slide_dir = width_dir.cross(Vec3::Y).normalize_or_zero();
    if (handle_top - top_center).dot(slide_dir) > 0.0 {
        slide_dir = -slide_dir;
    }
    if slide.flip.unwrap_or(false) {
        slide_dir = -slide_dir;
    }
    let half_width = (width - 0.05 - 0.01).max(0.04) * 0.5;
    let top_height = 0.6;
    let mut points = Vec::with_capacity(41);
    for index in 0..=40 {
        let t = index as f32 / 40.0;
        let height = if t < 0.15 {
            top_height * (1.0 - 2.0 * t * t / 0.15)
        } else if t > 0.85 {
            top_height * 0.02 * (1.0 - t) / 0.15
        } else {
            top_height * 0.7 * (1.0 - (t - 0.15) / 0.7).powi(2) + top_height * 0.02
        }
        .max(0.0);
        let mut point = top_center + slide_dir * (1.3 * t);
        point.y = height;
        points.push(point);
    }
    if let Some(last) = points.last_mut() {
        last.y = 0.0;
    }
    for (index, point) in points.iter_mut().enumerate().skip(37) {
        let blend = (index - 37) as f32 / 3.0;
        point.y *= 1.0 - blend * blend;
    }

    let base = rgb(&slide.color);
    let color = state_color(base, selected, highlighted, hovered, [1.0, 1.0, 1.0]);
    let bed_thickness = 0.004;
    let wall_height = 0.1;
    let wall_thickness = 0.003;
    let rail_radius = 0.003;

    let curve_normal = |index: usize| {
        let previous = points[index.saturating_sub(1)];
        let next = points[(index + 1).min(points.len() - 1)];
        let tangent = (next - previous).normalize_or_zero();
        tangent.cross(width_dir).normalize_or_zero()
    };

    for index in 0..points.len() - 1 {
        let a = points[index];
        let b = points[index + 1];
        let normal_a = curve_normal(index);
        let normal_b = curve_normal(index + 1);
        let a_left = a - width_dir * half_width;
        let a_right = a + width_dir * half_width;
        let b_left = b - width_dir * half_width;
        let b_right = b + width_dir * half_width;
        let down_a = -normal_a * bed_thickness;
        let down_b = -normal_b * bed_thickness;
        let inner_a = -normal_a;
        let inner_b = -normal_b;
        push_quad_normals_both(
            vertices,
            [a_left, a_right, b_right, b_left],
            [inner_a, inner_a, inner_b, inner_b],
            color,
        );
        push_quad_normals_both(
            vertices,
            [
                a_left + down_a,
                b_left + down_b,
                b_right + down_b,
                a_right + down_a,
            ],
            [normal_a, normal_b, normal_b, normal_a],
            color,
        );
        push_quad_normals_both(
            vertices,
            [a_left + down_a, b_left + down_b, b_left, a_left],
            [-width_dir; 4],
            color,
        );
        push_quad_normals_both(
            vertices,
            [a_right + down_a, a_right, b_right, b_right + down_b],
            [width_dir; 4],
            color,
        );
    }

    for side in [-1.0_f32, 1.0_f32] {
        for index in 0..points.len() - 1 {
            let t0 = index as f32 / 40.0;
            let t1 = (index + 1) as f32 / 40.0;
            let base0 = points[index] + width_dir * (half_width * side);
            let base1 = points[index + 1] + width_dir * (half_width * side);
            let outer0 = base0 + width_dir * (wall_thickness * side);
            let outer1 = base1 + width_dir * (wall_thickness * side);
            let height0 = wall_height * ((1.0 - t0) * 5.0).clamp(0.0, 1.0);
            let height1 = wall_height * ((1.0 - t1) * 5.0).clamp(0.0, 1.0);
            let top = |point: Vec3, height: f32| point + Vec3::Y * height;
            push_quad_both(
                vertices,
                base0,
                top(base0, height0),
                top(base1, height1),
                base1,
                color,
            );
            push_quad_both(
                vertices,
                outer0,
                outer1,
                top(outer1, height1),
                top(outer0, height0),
                color,
            );
            push_quad_both(
                vertices,
                top(base0, height0),
                top(outer0, height0),
                top(outer1, height1),
                top(base1, height1),
                color,
            );
        }

        let rail_points = points
            .iter()
            .enumerate()
            .filter_map(|(index, point)| {
                let t = index as f32 / 40.0;
                let height = wall_height * ((1.0 - t) * 5.0).clamp(0.0, 1.0);
                (height >= 0.002).then(|| {
                    *point
                        + width_dir * ((half_width + wall_thickness * 0.5) * side)
                        + Vec3::Y * (height + rail_radius)
                })
            })
            .collect::<Vec<_>>();
        push_curve_tube(vertices, &rail_points, rail_radius, color, 8);
    }
}

fn push_bridge(
    vertices: &mut Vec<Vertex>,
    bridge: &BridgeView,
    tube_by_id: &HashMap<&str, &TubeView>,
    selected: bool,
    highlighted: bool,
    hovered: bool,
) {
    let Some(tube_a) = tube_by_id.get(bridge.tube_a_id.as_str()) else {
        return;
    };
    let Some(tube_b) = tube_by_id.get(bridge.tube_b_id.as_str()) else {
        return;
    };
    let a1 = qdf_point(tube_a.position);
    let a2 = qdf_point(tube_a.far_point());
    let b1_raw = qdf_point(tube_b.position);
    let b2_raw = qdf_point(tube_b.far_point());
    let (b1, b2) = if a1.distance(b1_raw) <= a1.distance(b2_raw) {
        (b1_raw, b2_raw)
    } else {
        (b2_raw, b1_raw)
    };
    let along = a2 - a1;
    let plank_length = along.length();
    if plank_length < 0.01 {
        return;
    }
    let along_dir = along / plank_length;
    let mid_a = (a1 + a2) * 0.5;
    let mid_b = (b1 + b2) * 0.5;
    let gap_vector = mid_b - mid_a;
    let gap = gap_vector.length();
    if gap < 0.01 {
        return;
    }
    let across_dir = gap_vector / gap;
    let plank_gap = 0.004;
    let plank_width = (gap - 9.0 * plank_gap) / 9.0;
    if plank_width <= 0.001 {
        return;
    }
    let base = rgb(&bridge.color);
    let plank_color = state_color(base, selected, highlighted, hovered, [1.0, 1.0, 1.0]);
    let mut z_axis = across_dir;
    z_axis -= along_dir * z_axis.dot(along_dir);
    z_axis = z_axis.normalize_or_zero();
    let y_axis = z_axis.cross(along_dir).normalize_or_zero();
    let plank_thickness = 0.006;
    let sag = 0.12;
    for index in 0..9 {
        let v = (index as f32 + 0.5) / 9.0;
        let mut center = mid_a + gap_vector * v;
        center.y -= sag * 4.0 * v * (1.0 - v);
        push_box_basis(
            vertices,
            center,
            along_dir,
            y_axis,
            z_axis,
            Vec3::new(plank_length * 0.5, plank_thickness * 0.5, plank_width * 0.5),
            plank_color,
        );
    }

    let rope_color = [0.23, 0.16, 0.10];
    for (edge_a, edge_b) in [(a1, b1), (a2, b2)] {
        let points = (0..=16)
            .map(|step| {
                let t = step as f32 / 16.0;
                let mut point = edge_a.lerp(edge_b, t);
                point.y -= sag * 4.0 * t * (1.0 - t);
                point
            })
            .collect::<Vec<_>>();
        push_curve_tube(vertices, &points, 0.004, rope_color, 6);
    }
}

fn push_box_basis(
    vertices: &mut Vec<Vertex>,
    center: Vec3,
    x_axis: Vec3,
    y_axis: Vec3,
    z_axis: Vec3,
    half: Vec3,
    color: [f32; 3],
) {
    let corner = |x: f32, y: f32, z: f32| {
        center + x_axis * (half.x * x) + y_axis * (half.y * y) + z_axis * (half.z * z)
    };
    let p000 = corner(-1.0, -1.0, -1.0);
    let p100 = corner(1.0, -1.0, -1.0);
    let p110 = corner(1.0, 1.0, -1.0);
    let p010 = corner(-1.0, 1.0, -1.0);
    let p001 = corner(-1.0, -1.0, 1.0);
    let p101 = corner(1.0, -1.0, 1.0);
    let p111 = corner(1.0, 1.0, 1.0);
    let p011 = corner(-1.0, 1.0, 1.0);
    for (a, b, c, d) in [
        (p001, p101, p111, p011),
        (p100, p000, p010, p110),
        (p101, p100, p110, p111),
        (p010, p000, p001, p011),
        (p110, p010, p011, p111),
        (p000, p100, p101, p001),
    ] {
        push_quad_both(vertices, a, b, c, d, color);
    }
}

fn push_curve_tube(
    vertices: &mut Vec<Vertex>,
    points: &[Vec3],
    radius: f32,
    color: [f32; 3],
    segments: usize,
) {
    for segment in points.windows(2) {
        push_cylinder_segments(vertices, segment[0], segment[1], radius, color, segments);
    }
}

fn qdf_point(point: [f64; 3]) -> Vec3 {
    Vec3::new(
        point[0] as f32 * QDF_SCALE as f32,
        point[1] as f32 * QDF_SCALE as f32,
        point[2] as f32 * QDF_SCALE as f32,
    )
}

fn push_tube(vertices: &mut Vec<Vertex>, tube: &TubeView, color: [f32; 3], camera_eye: Vec3) {
    if tube.curved.unwrap_or(false)
        && let Some(curve_end) = tube.curve_end
    {
        push_curved_tube(
            vertices,
            tube.position,
            tube.direction,
            curve_end,
            tube.length,
            color,
            camera_eye,
        );
        return;
    }
    let start = qdf_point(tube.position);
    let end = qdf_point(tube.far_point());
    let along = end - start;
    let length = along.length();
    if length < 0.001 {
        return;
    }
    let direction = along / length;
    let trim = CAP_LENGTH.min(length * 0.25);
    let segments = lod_segments(camera_eye, (start + end) * 0.5);
    push_cylinder_segments(
        vertices,
        start + direction * trim,
        end - direction * trim,
        TUBE_RADIUS,
        color,
        segments,
    );
}

fn tube_color(color: &str) -> [f32; 3] {
    match color {
        "red" => [0.898, 0.243, 0.243],
        "green" => [0.220, 0.631, 0.412],
        "blue" => [0.192, 0.510, 0.808],
        "yellow" => [0.925, 0.788, 0.294],
        other => {
            let value = color_rgba(other);
            [value[0], value[1], value[2]]
        }
    }
}

fn push_curved_tube(
    vertices: &mut Vec<Vertex>,
    position: [f64; 3],
    direction: [f64; 4],
    curve_end: [f64; 3],
    length: f64,
    color: [f32; 3],
    camera_eye: Vec3,
) {
    let magnitude =
        (direction[0] * direction[0] + direction[1] * direction[1] + direction[2] * direction[2])
            .sqrt();
    if magnitude == 0.0 {
        return;
    }
    let start_dir = Vec3::new(
        (direction[0] / magnitude) as f32,
        (direction[1] / magnitude) as f32,
        (direction[2] / magnitude) as f32,
    );
    let end_dir = Vec3::new(
        curve_end[0] as f32,
        curve_end[1] as f32,
        curve_end[2] as f32,
    );
    let radius = (length + 5.0) as f32 * 0.01;
    if radius < 0.001 {
        return;
    }
    let center = qdf_point(position) + end_dir * radius;
    let steps = 24;
    let segments = lod_segments(camera_eye, Vec3::ZERO);
    let trim = (CAP_LENGTH / radius).min(FRAC_PI_2 * 0.25);
    let start_angle = trim;
    let end_angle = FRAC_PI_2 - trim;
    let point =
        |angle: f32| center - end_dir * (radius * angle.cos()) + start_dir * (radius * angle.sin());
    let mut previous = point(start_angle);
    for index in 1..=steps {
        let angle = start_angle + index as f32 / steps as f32 * (end_angle - start_angle);
        let next = point(angle);
        push_cylinder_segments(vertices, previous, next, TUBE_RADIUS, color, segments);
        previous = next;
    }
}

pub fn grid_vertices() -> Vec<Vertex> {
    // Drei's GridMaterial starts with a 10x10 plane and multiplies its x/z
    // coordinates by 1 + fadeDistance (8) for the infinite-grid shader.
    const EXTENT: f32 = 45.0;
    const COLOR: [f32; 3] = [0.0; 3];
    vec![
        Vertex::new(Vec3::new(-EXTENT, 0.0, -EXTENT), COLOR),
        Vertex::new(Vec3::new(EXTENT, 0.0, -EXTENT), COLOR),
        Vertex::new(Vec3::new(EXTENT, 0.0, EXTENT), COLOR),
        Vertex::new(Vec3::new(-EXTENT, 0.0, -EXTENT), COLOR),
        Vertex::new(Vec3::new(EXTENT, 0.0, EXTENT), COLOR),
        Vertex::new(Vec3::new(-EXTENT, 0.0, EXTENT), COLOR),
    ]
}

fn push_cylinder(vertices: &mut Vec<Vertex>, start: Vec3, end: Vec3, radius: f32, color: [f32; 3]) {
    push_cylinder_segments(vertices, start, end, radius, color, SIDES);
}

fn push_cylinder_segments(
    vertices: &mut Vec<Vertex>,
    start: Vec3,
    end: Vec3,
    radius: f32,
    color: [f32; 3],
    segments: usize,
) {
    let direction = end - start;
    let length = direction.length();
    if length < f32::EPSILON {
        return;
    }
    let axis = direction / length;
    let rotation = glam::Quat::from_rotation_arc(Vec3::Y, axis);
    for side in 0..segments {
        let theta0 = side as f32 / segments as f32 * std::f32::consts::TAU;
        let theta1 = (side + 1) as f32 / segments as f32 * std::f32::consts::TAU;
        let normal0 = rotation * Vec3::new(theta0.sin(), 0.0, theta0.cos());
        let normal1 = rotation * Vec3::new(theta1.sin(), 0.0, theta1.cos());
        let bottom0 = start + normal0 * radius;
        let bottom1 = start + normal1 * radius;
        let top0 = end + normal0 * radius;
        let top1 = end + normal1 * radius;
        vertices.extend([
            Vertex::with_normal(bottom0, color, normal0),
            Vertex::with_normal(bottom1, color, normal1),
            Vertex::with_normal(top0, color, normal0),
            Vertex::with_normal(top0, color, normal0),
            Vertex::with_normal(bottom1, color, normal1),
            Vertex::with_normal(top1, color, normal1),
        ]);
        vertices.extend([
            Vertex::with_normal(start, color, -axis),
            Vertex::with_normal(bottom1, color, -axis),
            Vertex::with_normal(bottom0, color, -axis),
            Vertex::with_normal(end, color, axis),
            Vertex::with_normal(top0, color, axis),
            Vertex::with_normal(top1, color, axis),
        ]);
    }
}

fn push_cone_segments(
    vertices: &mut Vec<Vertex>,
    start: Vec3,
    end: Vec3,
    radius: f32,
    color: [f32; 3],
    segments: usize,
) {
    let direction = end - start;
    let length = direction.length();
    if length < f32::EPSILON {
        return;
    }
    let axis = direction / length;
    let rotation = glam::Quat::from_rotation_arc(Vec3::Y, axis);
    for side in 0..segments {
        let theta0 = side as f32 / segments as f32 * std::f32::consts::TAU;
        let theta1 = (side + 1) as f32 / segments as f32 * std::f32::consts::TAU;
        let radial0 = rotation * Vec3::new(theta0.sin(), 0.0, theta0.cos());
        let radial1 = rotation * Vec3::new(theta1.sin(), 0.0, theta1.cos());
        let normal0 = (radial0 * length + axis * radius).normalize_or_zero();
        let normal1 = (radial1 * length + axis * radius).normalize_or_zero();
        let base0 = start + radial0 * radius;
        let base1 = start + radial1 * radius;
        vertices.extend([
            Vertex::with_normal(base0, color, normal0),
            Vertex::with_normal(base1, color, normal1),
            Vertex::with_normal(end, color, axis),
        ]);
        vertices.extend([
            Vertex::with_normal(start, color, -axis),
            Vertex::with_normal(base1, color, -axis),
            Vertex::with_normal(base0, color, -axis),
        ]);
    }
}

fn push_direction_arrow(
    vertices: &mut Vec<Vertex>,
    origin: Vec3,
    direction: Vec3,
    color: [f32; 3],
    scale: f32,
) {
    let direction = direction.normalize_or_zero();
    if direction.length_squared() < f32::EPSILON {
        return;
    }
    let shaft_start = origin + direction * (0.03 * scale);
    let shaft_end = origin + direction * (0.09 * scale);
    push_cylinder_segments(vertices, shaft_start, shaft_end, 0.005 * scale, color, 8);
    push_cone_segments(
        vertices,
        shaft_end,
        origin + direction * (0.12 * scale),
        0.012 * scale,
        color,
        8,
    );
}

#[cfg(test)]
fn push_octahedron(vertices: &mut Vec<Vertex>, center: Vec3, radius: f32, color: [f32; 3]) {
    let x = Vec3::X * radius;
    let y = Vec3::Y * radius;
    let z = Vec3::Z * radius;
    for (a, b, c) in [
        (x, y, z),
        (y, -x, z),
        (-x, -y, z),
        (-y, x, z),
        (y, x, -z),
        (-x, y, -z),
        (-y, -x, -z),
        (x, -y, -z),
    ] {
        vertices.extend([
            Vertex::new(center + a, color),
            Vertex::new(center + b, color),
            Vertex::new(center + c, color),
        ]);
    }
}

fn push_sphere(
    vertices: &mut Vec<Vertex>,
    center: Vec3,
    radius: f32,
    color: [f32; 3],
    segments: usize,
) {
    let grid = (0..=segments)
        .map(|iy| {
            let theta = std::f32::consts::PI * iy as f32 / segments as f32;
            (0..=segments)
                .map(|ix| {
                    let phi = std::f32::consts::TAU * ix as f32 / segments as f32;
                    let normal = Vec3::new(
                        -phi.cos() * theta.sin(),
                        theta.cos(),
                        phi.sin() * theta.sin(),
                    );
                    (center + normal * radius, normal)
                })
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();
    for iy in 0..segments {
        for ix in 0..segments {
            let a = grid[iy][ix + 1];
            let b = grid[iy][ix];
            let c = grid[iy + 1][ix];
            let d = grid[iy + 1][ix + 1];
            if iy != 0 {
                push_triangle_normals(vertices, [a, b, d], color);
            }
            if iy != segments - 1 {
                push_triangle_normals(vertices, [b, c, d], color);
            }
        }
    }
}

fn push_triangle_normals(
    vertices: &mut Vec<Vertex>,
    positions: [(Vec3, Vec3); 3],
    color: [f32; 3],
) {
    vertices
        .extend(positions.map(|(position, normal)| Vertex::with_normal(position, color, normal)));
}

fn push_quad_normals_both(
    vertices: &mut Vec<Vertex>,
    positions: [Vec3; 4],
    normals: [Vec3; 4],
    color: [f32; 3],
) {
    let [a, b, c, d] = positions;
    let [normal_a, normal_b, normal_c, normal_d] = normals;
    vertices.extend([
        Vertex::with_normal(a, color, normal_a),
        Vertex::with_normal(b, color, normal_b),
        Vertex::with_normal(c, color, normal_c),
        Vertex::with_normal(a, color, normal_a),
        Vertex::with_normal(c, color, normal_c),
        Vertex::with_normal(d, color, normal_d),
        Vertex::with_normal(a, color, -normal_a),
        Vertex::with_normal(c, color, -normal_c),
        Vertex::with_normal(b, color, -normal_b),
        Vertex::with_normal(a, color, -normal_a),
        Vertex::with_normal(d, color, -normal_d),
        Vertex::with_normal(c, color, -normal_c),
    ]);
}

fn push_triangle_both(vertices: &mut Vec<Vertex>, a: Vec3, b: Vec3, c: Vec3, color: [f32; 3]) {
    let normal = (b - a).cross(c - a).normalize_or_zero();
    vertices.extend([
        Vertex::with_normal(a, color, normal),
        Vertex::with_normal(b, color, normal),
        Vertex::with_normal(c, color, normal),
        Vertex::with_normal(a, color, -normal),
        Vertex::with_normal(c, color, -normal),
        Vertex::with_normal(b, color, -normal),
    ]);
}

fn push_quad_both(vertices: &mut Vec<Vertex>, a: Vec3, b: Vec3, c: Vec3, d: Vec3, color: [f32; 3]) {
    push_triangle_both(vertices, a, b, c, color);
    push_triangle_both(vertices, a, c, d, color);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn placeholder_scene_generates_geometry() {
        let mesh = SceneMesh::placeholder();
        assert!(mesh.vertices.len() > 300);
        assert!(mesh.vertices.iter().all(|vertex| {
            vertex.position.iter().all(|value| value.is_finite())
                && vertex.color.iter().all(|value| value.is_finite())
                && vertex.normal.iter().all(|value| value.is_finite())
        }));
    }

    #[test]
    fn grid_is_bounded_and_non_empty() {
        let grid = grid_vertices();
        assert_eq!(grid.len(), 6);
        assert!(grid.iter().all(|vertex| {
            vertex.position[1] == 0.0
                && vertex.position[0].abs() <= 45.0
                && vertex.position[2].abs() <= 45.0
        }));
    }

    fn finite(mesh: &SceneMesh) -> bool {
        mesh.vertices.iter().all(|vertex| {
            vertex.position.iter().all(|value| value.is_finite())
                && vertex.color.iter().all(|value| value.is_finite())
                && vertex.normal.iter().all(|value| value.is_finite())
        })
    }

    #[test]
    fn curved_tube_uses_scene_scale() {
        let design: DesignView = serde_json::from_value(serde_json::json!({
            "tubes": [{
                "id": "t_curve",
                "colorId": 2,
                "color": "red",
                "position": [0, 0, 0],
                "direction": [4, 0, 0, 0],
                "length": 35,
                "visible": true,
                "curved": true,
                "curveEnd": [0, 1, 0]
            }],
            "connectors": [],
            "panels": [],
            "slides": [],
            "corners": [],
            "bridges": []
        }))
        .expect("curved tube fixture");
        let mesh = SceneMesh::from_design(&design, &[], &[], 1);
        assert!(!mesh.vertices.is_empty());
        assert!(finite(&mesh));
        assert!(
            mesh.vertices
                .iter()
                .all(|vertex| vertex.position.iter().all(|value| value.abs() < 1.0))
        );
    }

    #[test]
    fn panel_materials_generate_distinct_geometry() {
        let mut solid_len = 0;
        for material in [
            "solid",
            "glass",
            "net",
            "climb",
            "mirror",
            "rainbow",
            "trampoline",
        ] {
            let design: DesignView = serde_json::from_value(serde_json::json!({
                "tubes": [],
                "connectors": [],
                "panels": [{
                    "id": "p_1",
                    "corners": [[0, 0, 0], [400, 0, 0], [400, 400, 0], [0, 400, 0]],
                    "color": "#3182ce",
                    "material": material
                }],
                "slides": [],
                "corners": [],
                "bridges": []
            }))
            .expect("panel fixture");
            let mesh = SceneMesh::from_design(&design, &[], &[], 2);
            assert!(!mesh.vertices.is_empty(), "{material}");
            assert!(finite(&mesh), "{material}");
            if material == "solid" {
                solid_len = mesh.vertices.len();
            } else if matches!(material, "net" | "climb" | "rainbow" | "trampoline") {
                assert_ne!(mesh.vertices.len(), solid_len, "{material}");
            }
        }
    }

    #[test]
    fn slide_and_bridge_generate_curved_volumetric_geometry() {
        let design: DesignView = serde_json::from_value(serde_json::json!({
            "tubes": [
                {
                    "id": "t_top",
                    "colorId": 4,
                    "color": "blue",
                    "position": [0, 400, 0],
                    "direction": [4, 0, 0, 0],
                    "length": 35,
                    "visible": true
                },
                {
                    "id": "t_handle",
                    "colorId": 3,
                    "color": "green",
                    "position": [0, 0, 0],
                    "direction": [0, 4, 0, 0],
                    "length": 35,
                    "visible": true
                },
                {
                    "id": "t_bridge_a",
                    "colorId": 2,
                    "color": "red",
                    "position": [0, 0, 800],
                    "direction": [4, 0, 0, 0],
                    "length": 35,
                    "visible": true
                },
                {
                    "id": "t_bridge_b",
                    "colorId": 5,
                    "color": "yellow",
                    "position": [0, 0, 1200],
                    "direction": [4, 0, 0, 0],
                    "length": 35,
                    "visible": true
                }
            ],
            "connectors": [],
            "panels": [],
            "slides": [{
                "id": "s_1",
                "topTubeId": "t_top",
                "handleTubeId": "t_handle",
                "color": "#e53e3e"
            }],
            "corners": [],
            "bridges": [{
                "id": "b_1",
                "tubeAId": "t_bridge_a",
                "tubeBId": "t_bridge_b",
                "color": "#38a169"
            }]
        }))
        .expect("slide and bridge fixture");
        let mesh = SceneMesh::from_design(&design, &["s_1".to_owned()], &[], 3);
        assert!(mesh.vertices.len() > 1000);
        assert!(finite(&mesh));
        assert!(
            mesh.vertices
                .iter()
                .any(|vertex| vertex.position[1] < -0.01),
            "bridge should sag below the tube plane"
        );
        assert!(
            mesh.vertices.iter().any(|vertex| vertex.position[1] > 0.4),
            "slide should rise above the top tube"
        );
    }

    #[test]
    fn hover_and_pending_creation_have_distinct_tube_emphasis() {
        let design: DesignView = serde_json::from_value(serde_json::json!({
            "tubes": [{
                "id": "t_1",
                "colorId": 4,
                "color": "blue",
                "position": [0, 0, 0],
                "direction": [4, 0, 0, 0],
                "length": 35,
                "visible": true
            }],
            "connectors": [],
            "panels": [],
            "slides": [],
            "corners": [],
            "bridges": []
        }))
        .expect("tube fixture");
        let plain = SceneMesh::from_design(&design, &[], &[], 4);
        assert!(
            estimated_vertex_capacity(&design, Vec3::new(2.0, 1.5, 2.0), 0,)
                >= plain.vertices.len()
        );
        let hovered = SceneMesh::from_design_with(
            &design,
            SceneEmphasis {
                selected: &[],
                highlighted: &[],
                hovered: Some("t_1"),
                panel_first: None,
                slide_first: None,
                bridge_first: None,
                camera_eye: Vec3::new(2.0, 1.5, 2.0),
                arrows: &[],
            },
            4,
        );
        let pending = SceneMesh::from_design_with(
            &design,
            SceneEmphasis {
                selected: &[],
                highlighted: &[],
                hovered: None,
                panel_first: Some("t_1"),
                slide_first: None,
                bridge_first: None,
                camera_eye: Vec3::new(2.0, 1.5, 2.0),
                arrows: &[],
            },
            4,
        );
        assert_ne!(plain.vertices[0].color, hovered.vertices[0].color);
        assert_ne!(plain.vertices[0].color, pending.vertices[0].color);
    }

    #[test]
    fn connector_direction_arrows_generate_3d_shaft_and_cone_geometry() {
        let design: DesignView = serde_json::from_value(serde_json::json!({
            "tubes": [],
            "connectors": [],
            "panels": [],
            "slides": [],
            "corners": [],
            "bridges": []
        }))
        .expect("empty fixture");
        let arrows = [ArrowMeshSpec {
            origin: Vec3::new(0.0, 0.4, 0.0),
            direction: Vec3::Y,
            color: [1.0, 0.0, 0.0],
            scale: 1.0,
            hovered: false,
        }];
        let mesh = SceneMesh::from_design_with(
            &design,
            SceneEmphasis {
                selected: &[],
                highlighted: &[],
                hovered: None,
                panel_first: None,
                slide_first: None,
                bridge_first: None,
                camera_eye: Vec3::new(2.0, 1.5, 2.0),
                arrows: &arrows,
            },
            1,
        );
        let vertices: Vec<_> = mesh
            .vertices
            .iter()
            .filter(|vertex| vertex.color == [1.0, 0.0, 0.0])
            .collect();
        assert!(vertices.len() >= 140);
        assert!(vertices.iter().all(|vertex| vertex.material == [0.0, 1.0]));
        assert!(vertices.iter().any(|vertex| vertex.position[1] >= 0.519));
        assert!(vertices.iter().any(|vertex| vertex.position[1] <= 0.431));

        let hovered_arrows = [ArrowMeshSpec {
            origin: Vec3::new(0.0, 0.4, 0.0),
            direction: Vec3::Y,
            color: [1.0, 0.0, 0.0],
            scale: 1.4,
            hovered: true,
        }];
        let hovered = SceneMesh::from_design_with(
            &design,
            SceneEmphasis {
                selected: &[],
                highlighted: &[],
                hovered: None,
                panel_first: None,
                slide_first: None,
                bridge_first: None,
                camera_eye: Vec3::new(2.0, 1.5, 2.0),
                arrows: &hovered_arrows,
            },
            1,
        );
        let hovered_vertices: Vec<_> = hovered
            .vertices
            .iter()
            .filter(|vertex| vertex.color == [1.0, 0.0, 0.0])
            .collect();
        assert!(
            hovered_vertices
                .iter()
                .any(|vertex| vertex.position[1] >= 0.567)
        );
        assert!(
            hovered_vertices
                .iter()
                .any(|vertex| vertex.emissive[0] > 0.0)
        );
    }
}
