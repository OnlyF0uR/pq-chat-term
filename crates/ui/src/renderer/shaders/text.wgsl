// Text shader with bitmap font texture sampling

struct VertexInput {
    @location(0) position: vec2<f32>,
    @location(1) tex_coords: vec2<f32>,
    @location(2) color: vec4<f32>,
}

struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) tex_coords: vec2<f32>,
    @location(1) color: vec4<f32>,
}

@group(0) @binding(0)
var t_font: texture_2d<f32>;
@group(0) @binding(1)
var s_font: sampler;

@vertex
fn vs_main(input: VertexInput) -> VertexOutput {
    var output: VertexOutput;

    // Convert from screen space to NDC
    output.clip_position = vec4<f32>(
        input.position.x * 2.0 - 1.0,
        1.0 - input.position.y * 2.0,
        0.0,
        1.0
    );

    output.tex_coords = input.tex_coords;
    output.color = input.color;

    return output;
}

@fragment
fn fs_main(input: VertexOutput) -> @location(0) vec4<f32> {
    // Sample the grayscale font texture (R channel is our alpha)
    let texture_alpha = textureSample(t_font, s_font, input.tex_coords).r;

    // If texture is black (0.0), discard the pixel, otherwise use the color
    if (texture_alpha < 0.1) {
        discard;
    }

    return vec4<f32>(input.color.rgb, input.color.a);
}
