// Rectangle shader for UI primitives
// Converts screen coordinates to NDC (Normalized Device Coordinates)

struct VertexInput {
    @location(0) position: vec2<f32>,
    @location(1) color: vec4<f32>,
}

struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) color: vec4<f32>,
}

@vertex
fn vs_main(input: VertexInput) -> VertexOutput {
    var output: VertexOutput;

    // Convert from screen space (0,0 top-left) to NDC (-1,-1 bottom-left to 1,1 top-right)
    // Assuming position is in normalized coordinates [0..1]
    output.clip_position = vec4<f32>(
        input.position.x * 2.0 - 1.0,
        1.0 - input.position.y * 2.0,
        0.0,
        1.0
    );

    output.color = input.color;

    return output;
}

@fragment
fn fs_main(input: VertexOutput) -> @location(0) vec4<f32> {
    return input.color;
}
