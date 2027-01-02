// Motion-aware temporal reconstruction, bounded block search on adjacent native frames.
// A low-confidence match selects a source rather than cross-fading unrelated pixels.
@group(0) @binding(0) var old_frame: texture_2d<f32>;
@group(0) @binding(1) var new_frame: texture_2d<f32>;
@group(0) @binding(2) var linear_sampler: sampler;
@group(0) @binding(3) var<uniform> params: vec4<f32>; // phase, search step, width, height
@vertex fn vs(@builtin(vertex_index) index: u32) -> @builtin(position) vec4<f32> {
    let x = f32((index << 1u) & 2u);
    let y = f32(index & 2u);
    return vec4<f32>(x * 2.0 - 1.0, 1.0 - y * 2.0, 0.0, 1.0);
}
fn luma(c: vec3<f32>) -> f32 { return dot(c, vec3<f32>(0.299,0.587,0.114)); }
fn old_at(p: vec2<f32>) -> vec3<f32> {
    return textureSampleLevel(old_frame, linear_sampler, p / params.zw, 0.0).rgb;
}
fn new_at(p: vec2<f32>) -> vec3<f32> {
    return textureSampleLevel(new_frame, linear_sampler, p / params.zw, 0.0).rgb;
}
@fragment fn fs(@builtin(position) pixel: vec4<f32>) -> @location(0) vec4<f32> {
    let t = params.x;
    let p = pixel.xy;
    let center = floor(p / 8.0) * 8.0 + vec2<f32>(4.0);
    var best = 100.0;
    var motion = vec2<f32>(0.0);
    // Evaluate four offsets along both axes plus center, with a five-tap SAD.
    let radius = select(2,1,params.y<=2.0);
    for (var y = -radius; y <= radius; y++) {
        for (var x = -radius; x <= radius; x++) {
            let d = vec2<f32>(f32(x),f32(y)) * params.y;
            let a = center - d*t;
            let b = center + d*(1.0-t);
            var score = length(d)*0.001;
            for (var k = -1; k <= 1; k++) {
                let h = vec2<f32>(f32(k)*3.0,0.0);
                let v = vec2<f32>(0.0,f32(k)*3.0);
                score += abs(luma(old_at(a+h))-luma(new_at(b+h)));
                score += abs(luma(old_at(a+v))-luma(new_at(b+v)));
            }
            if (score < best) { best=score; motion=d; }
        }
    }
    let a = old_at(p-motion*t);
    let b = new_at(p+motion*(1.0-t));
    if (best > 0.65 || length(a-b) > 0.45) {
        return vec4<f32>(select(a,b,t>=0.5),1.0);
    }
    return vec4<f32>(mix(a,b,t),1.0);
}
