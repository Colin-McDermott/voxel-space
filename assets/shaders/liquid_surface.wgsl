// Liquid surface shader with animated waves
// Placeholder for custom liquid rendering

struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) world_position: vec3<f32>,
    @location(1) uv: vec2<f32>,
}

struct LiquidUniforms {
    color: vec4<f32>,
    time: f32,
    wave_scale: f32,
    wave_speed: f32,
}

@group(2) @binding(0)
var<uniform> liquid: LiquidUniforms;

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    // Animated wave pattern
    let wave1 = sin(in.uv.x * liquid.wave_scale + liquid.time * liquid.wave_speed);
    let wave2 = sin(in.uv.y * liquid.wave_scale * 1.3 + liquid.time * liquid.wave_speed * 0.7);
    let wave = (wave1 + wave2) * 0.5;

    // Surface shimmer
    let shimmer = 0.1 * wave;

    // Fresnel-like edge effect
    let depth_factor = 0.7 + 0.3 * wave;

    return vec4<f32>(
        liquid.color.rgb + shimmer,
        liquid.color.a * depth_factor
    );
}
