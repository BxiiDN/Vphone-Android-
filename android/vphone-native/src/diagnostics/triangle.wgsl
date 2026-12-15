// Sumber triangle.spv (dua entry point, vs dan fs):
//   naga --keep-coordinate-space triangle.wgsl triangle.spv   (naga-cli 31.0.1)
// Segitiga menutup setengah target (sudut kiri atas di Vulkan) dan diwarnai dari tekstur 8x8.
struct Out { @builtin(position) pos: vec4<f32>, @location(0) uv: vec2<f32> }

@group(0) @binding(0) var tex: texture_2d<f32>;
@group(0) @binding(1) var smp: sampler;

@vertex fn vs(@builtin(vertex_index) i: u32) -> Out {
    let x = f32(i & 1u) * 2.0 - 1.0;
    let y = f32(i >> 1u) * 2.0 - 1.0;
    return Out(vec4<f32>(x, y, 0.0, 1.0), vec2<f32>(x * 0.5 + 0.5, y * 0.5 + 0.5));
}

@fragment fn fs(in: Out) -> @location(0) vec4<f32> {
    return textureSampleLevel(tex, smp, in.uv, 0.0);
}
