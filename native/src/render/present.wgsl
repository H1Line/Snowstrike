@group(0) @binding(0) var viewport:texture_2d<f32>;
@group(0) @binding(1) var image_sampler:sampler;

struct Quad {
    @builtin(position) clip:vec4f,
    @location(0) uv:vec2f,
}
@vertex fn vs(@builtin(vertex_index) i:u32)->Quad {
    let xy=vec2f(f32((i<<1u)&2u),f32(i&2u));
    return Quad(vec4f(xy*2.-1.,0.,1.),vec2f(xy.x,1.-xy.y));
}
@fragment fn fs(v:Quad)->@location(0) vec4f {
    return textureSample(viewport,image_sampler,v.uv);
}
@fragment fn srgb(v:Quad)->@location(0) vec4f {
    let c=textureSample(viewport,image_sampler,v.uv).rgb;
    let linear=select(pow((c+vec3f(0.055))/1.055,vec3f(2.4)),c/12.92,c<=vec3f(0.04045));
    return vec4f(linear,1.);
}
