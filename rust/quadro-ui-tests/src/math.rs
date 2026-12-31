use crate::common::{Point, Rect};

const EYE: [f64; 3] = [2.0, 1.5, 2.0];
const TARGET: [f64; 3] = [0.0, 0.0, 0.0];
const UP: [f64; 3] = [0.0, 1.0, 0.0];

fn subtract(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn normalize(value: [f64; 3]) -> [f64; 3] {
    let length = (value[0] * value[0] + value[1] * value[1] + value[2] * value[2]).sqrt();
    [value[0] / length, value[1] / length, value[2] / length]
}

fn camera_basis() -> ([f64; 3], [f64; 3], [f64; 3]) {
    let z = normalize(subtract(EYE, TARGET));
    let x = normalize(cross(UP, z));
    let y = cross(z, x);
    (x, y, z)
}

pub fn project_qdf(viewport: &Rect, point: [f64; 3]) -> Point {
    let (x_axis, y_axis, z_axis) = camera_basis();
    let relative = [
        point[0] * 0.001 - EYE[0],
        point[1] * 0.001 - EYE[1],
        point[2] * 0.001 - EYE[2],
    ];
    let width = viewport.right - viewport.left;
    let height = viewport.bottom - viewport.top;
    let aspect = width / height;
    let tan_half_fov = (50.0_f64.to_radians() / 2.0).tan();
    let distance = -dot(relative, z_axis);
    let ndc_x = dot(relative, x_axis) / (aspect * tan_half_fov * distance);
    let ndc_y = dot(relative, y_axis) / (tan_half_fov * distance);
    Point {
        x: viewport.left + (ndc_x + 1.0) * width / 2.0,
        y: viewport.top + (1.0 - ndc_y) * height / 2.0,
    }
}
