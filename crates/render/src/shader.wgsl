struct Globals {
    viewport: vec2<f32>,
    padding: vec2<f32>,
};

@group(0) @binding(0) var<uniform> globals: Globals;

struct VsOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) color: vec4<f32>,
};

struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
}

@vertex
fn vs_main(
    @location(0) corner: vec2<f32>, // unit quad
    @location(1) instance_pos: vec2<f32>,
    @location(2) instance_size: vec2<f32>,
    @location(3) instance_color: vec4<f32>,
) -> VsOut {
    let vertex_pos = instance_pos + corner * instance_size;
    let clip_pos = vec2<f32>(
        vertex_pos.x / globals.viewport.x * 2.0 - 1.0,
        1.0 - vertex_pos.y / globals.viewport.y * 2.0
    );

    var out: VsOut;
    out.clip = vec4<f32>(clip_pos, 0.0, 1.0);
    out.color = instance_color;

    return out;
}

@fragment
fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
    return in.color;
}
