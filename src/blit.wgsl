// Puts the finished picture on the screen, faded and crept a few pixels.

struct Uniforms {
    // How far the sheet has crept, as a share of the picture.
    offset: vec2<f32>,
    fade: f32,
    zoom: f32,
    // 1 to draw scan lines and darken the corners, 0 for neither.
    tube: f32,
    pad0: f32,
    pad1: f32,
    pad2: f32,
}

@group(0) @binding(0) var<uniform> u: Uniforms;
@group(0) @binding(1) var picture: texture_2d<f32>;
@group(0) @binding(2) var smoothly: sampler;

struct Corner {
    @builtin(position) position: vec4<f32>,
    @location(0) uv: vec2<f32>,
}

// One triangle that covers the whole screen.
@vertex
fn vs(@builtin(vertex_index) i: u32) -> Corner {
    let uv = vec2<f32>(f32((i << 1u) & 2u), f32(i & 2u));
    var corner: Corner;
    corner.position = vec4<f32>(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0, 0.0, 1.0);
    corner.uv = uv;
    return corner;
}

@fragment
fn fs(corner: Corner) -> @location(0) vec4<f32> {
    let uv = (corner.uv - 0.5) / u.zoom + 0.5 + u.offset;
    var light = u.fade;
    // As on a tube: every fourth row or so a little darker, and the corners darker still.
    if u.tube > 0.0 {
        if corner.position.y % 4.0 < 1.5 {
            light *= 0.84;
        }
        light *= 1.0 - 0.55 * smoothstep(0.3, 0.75, distance(corner.uv, vec2<f32>(0.5, 0.5)));
    }
    return vec4<f32>(textureSample(picture, smoothly, uv).rgb * light, 1.0);
}
