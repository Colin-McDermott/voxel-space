// Atmospheric scattering shader for planets
// Placeholder for space/planet atmosphere rendering

struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) view_dir: vec3<f32>,
    @location(1) world_position: vec3<f32>,
}

struct AtmosphereUniforms {
    planet_center: vec3<f32>,
    planet_radius: f32,
    atmosphere_radius: f32,
    sun_direction: vec3<f32>,
    rayleigh_color: vec3<f32>,
    mie_color: vec3<f32>,
}

@group(2) @binding(0)
var<uniform> atmosphere: AtmosphereUniforms;

// Simple atmospheric scattering approximation
fn atmosphere_color(view_dir: vec3<f32>, sun_dir: vec3<f32>) -> vec4<f32> {
    let sun_dot = max(dot(view_dir, sun_dir), 0.0);

    // Rayleigh scattering (blue sky)
    let rayleigh = atmosphere.rayleigh_color * (1.0 - sun_dot * 0.3);

    // Mie scattering (sun glow)
    let mie_phase = pow(sun_dot, 8.0);
    let mie = atmosphere.mie_color * mie_phase;

    // Combine
    let color = rayleigh + mie;
    let alpha = 0.3 + 0.4 * (1.0 - abs(view_dir.y));

    return vec4<f32>(color, alpha);
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let view_dir = normalize(in.view_dir);
    return atmosphere_color(view_dir, atmosphere.sun_direction);
}
