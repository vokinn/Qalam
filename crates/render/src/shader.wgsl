struct Globals {
    viewport: vec2<f32>,
    padding: vec2<f32>,
};

@group(0) @binding(0) var<uniform> globals: Globals;
@group(1) @binding(0) var atlas_texture: texture_2d<f32>;
@group(1) @binding(1) var atlas_sampler: sampler;

struct VsOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) color: vec4<f32>,
};

@vertex
fn vs_main(
    @location(0) corner: vec2<f32>,
    @location(1) instance_pos: vec2<f32>,
    @location(2) instance_size: vec2<f32>,
    @location(3) instance_uv: vec4<f32>,
    @location(4) instance_color: vec4<f32>,
) -> VsOut {
    let vertex_pos = instance_pos + corner * instance_size;
    let clip_pos = vec2<f32>(
        vertex_pos.x / globals.viewport.x * 2.0 - 1.0,
        1.0 - vertex_pos.y / globals.viewport.y * 2.0
    );

    var out: VsOut;
    out.clip = vec4<f32>(clip_pos, 0.0, 1.0);
    out.uv = mix(instance_uv.xy, instance_uv.zw, corner);
    out.color = instance_color;

    return out;
}

@fragment
fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
    let coverage = textureSample(atlas_texture, atlas_sampler, in.uv).r;
    return vec4<f32>(in.color.rgb, in.color.a * coverage);
}
