@group(0) @binding(0) var glyphs:texture_2d<f32>;
@group(0) @binding(1) var icons:texture_2d<f32>;
@group(0) @binding(2) var linear_sampler:sampler;
@group(0) @binding(3) var preview:texture_2d<f32>;
@group(0) @binding(4) var<uniform> tablet:vec4f;
@group(0) @binding(5) var terrain:texture_2d<f32>;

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
fn paint(v:Varyings)->vec4f {
    if v.uv.x<0. {return v.tint;}
    if v.uv.x<1.5 {
        let mask=textureSampleLevel(glyphs,linear_sampler,v.uv,0.).r;
        return vec4f(v.tint.rgb,v.tint.a*mask);
    }
    if v.uv.x<3.5 {
        return v.tint*textureSampleLevel(icons,linear_sampler,v.uv-vec2f(2.,0.),0.);
    }
    if v.uv.x<5.5 {
        return textureSampleLevel(preview,linear_sampler,v.uv-vec2f(4.,0.),0.);
    }
    return textureSampleLevel(terrain,linear_sampler,v.uv-vec2f(6.,0.),0.);
}

@fragment fn fs(v:Varyings)->@location(0) vec4f {
    let base=paint(v);
    if tablet.z==0. {return base;}
    // UI/tablet.gdshader is affine in the source colour, so the same
    // transform can run on each layer before alpha blending on the display.
    let uv=(v.clip.xy-vec2f(96.,74.+tablet.y))/vec2f(960.,500.);
    if any(uv<vec2f(0.)) || any(uv>=vec2f(1.)) {return base;}
    let time=tablet.x;
    let luma=dot(base.rgb,vec3f(.27,.64,.09));
    let color=mix(base.rgb,vec3f(luma),.65);
    let scan=sin(v.clip.y*2.0944+time*1.7)*.036;
    let pulse=.026*sin(time*9.3)+.014*sin(time*16.8+uv.y*3.);
    let flutter=smoothstep(.7,1.,sin(time*2.8))*sin(time*37.)*.023;
    let edge=dot(uv-.5,uv-.5);
    let x=uv.x+.43*uv.y;
    let sheen=smoothstep(.16,.18,x)-smoothstep(.18,.65,x);
    let sweep=max(0.,1.-abs(uv.y-fract(time*.15)*1.3+.15)*14.);
    return vec4f(color*(1.07+pulse+flutter+scan-.23*edge)+vec3f(.017*sheen+.038*sweep),base.a);
}
