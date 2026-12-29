struct Camera {
    matrix: mat4x4<f32>,
};

@group(0) @binding(0) var<uniform> camera: Camera;

struct VertexOut {
    @builtin(position) position: vec4<f32>,
    @location(0) color: vec3<f32>,
};

@vertex
fn vertex(
    @location(0) position: vec3<f32>,
    @location(1) color: vec3<f32>,
) -> VertexOut {
    return VertexOut(camera.matrix * vec4(position, 1.0), color);
}

@fragment
fn fragment(input: VertexOut) -> @location(0) vec4<f32> {
    return vec4(input.color, 1.0);
}
