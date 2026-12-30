struct Camera {
    matrix: mat4x4<f32>,
    grid_origin: vec4<f32>,
    camera_pos: vec4<f32>,
};

@group(0) @binding(0) var<uniform> camera: Camera;

const PI: f32 = 3.141592653589793;

struct VertexOut {
    @builtin(position) position: vec4<f32>,
    @location(0) color: vec3<f32>,
    @location(1) world_position: vec3<f32>,
    @location(2) normal: vec3<f32>,
    @location(3) material: vec2<f32>,
    @location(4) emissive: vec3<f32>,
};

@vertex
fn vertex(
    @location(0) position: vec3<f32>,
    @location(1) color: vec3<f32>,
    @location(2) normal: vec3<f32>,
    @location(3) material: vec2<f32>,
    @location(4) emissive: vec3<f32>,
) -> VertexOut {
    return VertexOut(
        camera.matrix * vec4(position, 1.0),
        color,
        position,
        normal,
        material,
        emissive,
    );
}

@fragment
fn fragment(input: VertexOut) -> @location(0) vec4<f32> {
    let base_color = srgb_to_linear(input.color);
    let n = normalize(input.normal);
    let view_dir = normalize(camera.camera_pos.xyz - input.world_position);
    let metalness = clamp(input.material.x, 0.0, 1.0);
    let roughness = clamp(input.material.y, 0.0, 1.0);
    let diffuse_color = base_color * (1.0 - metalness);

    let light_a = normalize(vec3<f32>(5.0, 8.0, 5.0));
    let light_b = normalize(vec3<f32>(-3.0, 4.0, -3.0));
    let n_dot_a = max(dot(n, light_a), 0.0);
    let n_dot_b = max(dot(n, light_b), 0.0);
    let irradiance =
        vec3<f32>(0.6) + vec3<f32>(n_dot_a) + vec3<f32>(0.4 * n_dot_b);
    var radiance = irradiance * diffuse_color / PI + input.emissive;

    let f0 = mix(vec3<f32>(0.04), base_color, vec3<f32>(metalness));
    radiance += ggx_specular(n, view_dir, light_a, roughness, f0) * n_dot_a;
    radiance += ggx_specular(n, view_dir, light_b, roughness, f0) * (0.4 * n_dot_b);

    return vec4<f32>(linear_to_srgb(aces_filmic(radiance)), 1.0);
}

struct GridVertexOut {
    @builtin(position) position: vec4<f32>,
    @location(0) local_position: vec3<f32>,
    @location(1) world_position: vec3<f32>,
};

@vertex
fn grid_vertex(
    @location(0) position: vec3<f32>,
    @location(1) _color: vec3<f32>,
) -> GridVertexOut {
    return GridVertexOut(
        camera.matrix * vec4(position, 1.0),
        position,
        position,
    );
}

fn fwidth2(value: vec2<f32>) -> vec2<f32> {
    return abs(dpdx(value)) + abs(dpdy(value));
}

fn get_grid(local_position: vec3<f32>, size: f32, thickness: f32) -> f32 {
    let r = local_position.xz / size;
    let grid = abs(fract(r - vec2<f32>(0.5)) - vec2<f32>(0.5)) / fwidth2(r);
    let line = min(grid.x, grid.y) + 1.0 - thickness;
    return 1.0 - min(line, 1.0);
}

fn srgb_to_linear(color: vec3<f32>) -> vec3<f32> {
    let low = color / 12.92;
    let high = pow((color + vec3<f32>(0.055)) / 1.055, vec3<f32>(2.4));
    return select(high, low, color <= vec3<f32>(0.04045));
}

fn linear_to_srgb(color: vec3<f32>) -> vec3<f32> {
    let low = color * 12.92;
    let high = 1.055 * pow(color, vec3<f32>(1.0 / 2.4)) - vec3<f32>(0.055);
    return select(high, low, color <= vec3<f32>(0.0031308));
}

fn aces_filmic(color: vec3<f32>) -> vec3<f32> {
    let input_matrix = mat3x3<f32>(
        vec3<f32>(0.59719, 0.07600, 0.02840),
        vec3<f32>(0.35458, 0.90834, 0.13383),
        vec3<f32>(0.04823, 0.01566, 0.83777),
    );
    let output_matrix = mat3x3<f32>(
        vec3<f32>(1.60475, -0.10208, -0.00327),
        vec3<f32>(-0.53108, 1.10813, -0.07276),
        vec3<f32>(-0.07367, -0.00605, 1.07602),
    );
    var value = input_matrix * (color / 0.6);
    value = (value * (value + vec3<f32>(0.0245786)) - vec3<f32>(0.000090537))
        / (value * (vec3<f32>(0.983729) * value + vec3<f32>(0.4329510))
            + vec3<f32>(0.238081));
    return clamp(output_matrix * value, vec3<f32>(0.0), vec3<f32>(1.0));
}

fn ggx_specular(
    normal: vec3<f32>,
    view_dir: vec3<f32>,
    light_dir: vec3<f32>,
    roughness: f32,
    f0: vec3<f32>,
) -> vec3<f32> {
    let n_dot_l = max(dot(normal, light_dir), 0.0);
    if n_dot_l <= 0.0 {
        return vec3<f32>(0.0);
    }
    let half_dir = normalize(view_dir + light_dir);
    let n_dot_v = max(dot(normal, view_dir), 0.0001);
    let n_dot_h = max(dot(normal, half_dir), 0.0);
    let v_dot_h = max(dot(view_dir, half_dir), 0.0);
    let alpha = max(roughness * roughness, 0.001);
    let alpha_squared = alpha * alpha;
    let denominator = n_dot_h * n_dot_h * (alpha_squared - 1.0) + 1.0;
    let distribution =
        alpha_squared / (PI * denominator * denominator);
    let gv = n_dot_l * sqrt(alpha_squared + (1.0 - alpha_squared) * n_dot_v * n_dot_v);
    let gl = n_dot_v * sqrt(alpha_squared + (1.0 - alpha_squared) * n_dot_l * n_dot_l);
    let visibility = 0.5 / max(gv + gl, 0.001);
    let fresnel =
        f0 + (vec3<f32>(1.0) - f0) * pow(1.0 - v_dot_h, 5.0);
    return distribution * visibility * fresnel;
}

@fragment
fn grid_fragment(input: GridVertexOut) -> @location(0) vec4<f32> {
    let cell_size = 0.04;
    let section_size = 0.2;
    let cell_thickness = 0.5;
    let section_thickness = 1.0;
    let fade_distance = 8.0;
    let fade_strength = 1.0;
    let fade_from = 1.0;

    let g1 = get_grid(input.local_position, cell_size, cell_thickness);
    let g2 = get_grid(input.local_position, section_size, section_thickness);

    let fade_origin = camera.grid_origin.xyz * fade_from;
    let dist = distance(fade_origin, input.world_position);
    let d = 1.0 - min(dist / fade_distance, 1.0);
    let cell_color = linear_to_srgb(aces_filmic(srgb_to_linear(
        vec3<f32>(0.7529412, 0.7529412, 0.78431374),
    )));
    let section_color = linear_to_srgb(aces_filmic(srgb_to_linear(
        vec3<f32>(0.627451, 0.627451, 0.6901961),
    )));
    let color = mix(
        cell_color,
        section_color,
        min(1.0, section_thickness * g2),
    );

    let raw_alpha = (g1 + g2) * pow(d, fade_strength);
    let alpha = mix(0.75 * raw_alpha, raw_alpha, g2);
    if alpha <= 0.0 {
        discard;
    }
    return vec4<f32>(color, alpha);
}
