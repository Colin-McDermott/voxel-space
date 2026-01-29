// Build grid shader
// Placeholder for custom grid rendering with infinite fade effect

struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) world_position: vec3<f32>,
}

struct GridUniforms {
    color: vec4<f32>,
    grid_size: f32,
    fade_distance: f32,
}

@group(2) @binding(0)
var<uniform> grid: GridUniforms;

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    // Distance-based fade
    let dist = length(in.world_position.xz);
    let fade = 1.0 - smoothstep(0.0, grid.fade_distance, dist);

    return vec4<f32>(grid.color.rgb, grid.color.a * fade);
}
