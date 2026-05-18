// ─────────────────────────────────────────────
// DATA STRUCTURES
// ─────────────────────────────────────────────

// VertexInput: the data arriving for each vertex (corner of a shape).
// @location(N) matches the slot number set up in Rust's pipeline descriptor.

struct VertexInput{
    @location(0) position: vec3<f32>,
    @location(1) color: vec3<f32>,
    @location(2)instance_offset: vec3<f32>,
}

// VertexOutput: the data passed from the vertex shader to the fragment shader.

struct VertexOutput{
    // @builtin(position) is the final screen position. The GPU requires this.
    @builtin(position) clip_position: vec4<f32>,
    
    // @location(0) passes custom data to the fragment shader. Here we pass colour.
    @location(0) color: vec3<f32>,
}

// ─────────────────────────────────────────────
// VERTEX SHADER
// ─────────────────────────────────────────────
// Runs once per vertex (corner of each triangle).
// For 10 instances of a 3-vertex triangle, this runs 30 times.
@vertex
fn vs_main(in: VertexInput) -> VertexOutput
{
    var out: VertexOutput;
    out.clip_position = vec4<f32>(in.position.x + in.instance_offset.x, in.position.y + in.instance_offset.y, in.position.z, 1.0);
    out.color = in.color;
    return out;
}

// ─────────────────────────────────────────────
// FRAGMENT SHADER
// ─────────────────────────────────────────────
// Runs once per pixel inside the triangle.
// Returns the colour of that pixel.
@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    // vec4 is a 4-component colour: red, green, blue, alpha (opacity).
    // in.color is a vec3 (no alpha), so we append 1.0 (fully opaque).
    return vec4<f32>(in.color, 1.0);
}