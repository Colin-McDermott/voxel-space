// Ghost block preview shader - semi-transparent with pulsing effect
// Placeholder for custom ghost block rendering

struct VertexInput {
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
}

struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) world_normal: vec3<f32>,
    @location(1) world_position: vec3<f32>,
}

struct GhostUniforms {
    color: vec4<f32>,
    time: f32,
    can_place: f32,  // 1.0 = valid, 0.0 = invalid
}

@group(2) @binding(0)
var<uniform> ghost: GhostUniforms;

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    // Pulsing alpha
    let pulse = 0.4 + 0.1 * sin(ghost.time * 3.0);

    // Color based on validity
    var base_color = ghost.color.rgb;
    if ghost.can_place < 0.5 {
        base_color = vec3<f32>(1.0, 0.2, 0.2);  // Red for invalid
    }

    // Edge highlighting
    let normal = normalize(in.world_normal);
    let edge = 1.0 - abs(dot(normal, vec3<f32>(0.0, 1.0, 0.0)));
    let edge_glow = edge * 0.3;

    return vec4<f32>(base_color + edge_glow, pulse);
}
