@group(0) @binding(0) var glyphs:texture_2d<f32>;
@group(0) @binding(1) var icons:texture_2d<f32>;
@group(0) @binding(2) var linear_sampler:sampler;
@group(0) @binding(3) var preview:texture_2d<f32>;

struct Varyings {
    @builtin(position) clip:vec4f,
    @location(0) uv:vec2f,
    @location(1) tint:vec4f,
}

@vertex fn vs(@location(0) pos:vec2f, @location(1) uv:vec2f, @location(2) tint:vec4f)->Varyings {
    let xy=(pos/vec2f(576.,324.)-1.)*vec2f(1.,-1.);
    return Varyings(vec4f(xy,0.,1.),uv,tint);
}

// A single indexed draw, in painter's order. UV.x selects solid colour,
// the Inter coverage atlas, or the real-time equipment preview atlas.
@fragment fn fs(v:Varyings)->@location(0) vec4f {
    if v.uv.x<0. {return v.tint;}
    if v.uv.x<1.5 {
        let mask=textureSampleLevel(glyphs,linear_sampler,v.uv,0.).r;
        return vec4f(v.tint.rgb,v.tint.a*mask);
    }
    if v.uv.x<3.5 {
        return v.tint*textureSampleLevel(icons,linear_sampler,v.uv-vec2f(2.,0.),0.);
    }
    return textureSampleLevel(preview,linear_sampler,v.uv-vec2f(4.,0.),0.);
}
