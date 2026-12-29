// The art is authored for the compatibility renderer's sRGB output. The
// viewport stores those same display values in an unorm texture.
struct Lamp {
    position_range: vec4f,
    color_attenuation: vec4f,
}

struct Scene {
    projection: mat4x4f,
    inv_projection: mat4x4f,
    camera: mat4x4f,
    light: array<mat4x4f,4>,
    split: vec4f,
    texel: vec4f,
    eye: vec4f,
    atmosphere: vec4f,
    sun: vec4f,
    lights: array<Lamp,24>,
    // 53 first-person matrices followed by 19 skaters with 40 matrices each.
    bones: array<mat4x4f,813>,
}
@group(0) @binding(0) var<uniform> scene: Scene;
@group(1) @binding(0) var cloth: texture_2d_array<f32>;
@group(1) @binding(1) var polar: texture_2d<f32>;
@group(1) @binding(2) var gouache: texture_2d<f32>;
@group(1) @binding(3) var surface_color: texture_2d<f32>;
@group(1) @binding(4) var surface_normal: texture_2d<f32>;
@group(1) @binding(5) var surface_orm: texture_2d<f32>;
@group(1) @binding(6) var paint_sampler: sampler;
@group(1) @binding(7) var tile_sampler: sampler;
@group(1) @binding(8) var shadow_map: texture_depth_2d;
@group(1) @binding(9) var shadow_sampler: sampler_comparison;
@group(1) @binding(10) var expressions: texture_2d<f32>;
@group(1) @binding(11) var labels: texture_2d<f32>;

struct Vertex {
    @location(0) position:vec3f,
    @location(1) normal:vec3f,
    @location(2) uv:vec2f,
    @location(3) finish:vec2f,
    @location(4) color:vec4f,
    @location(5) joints:vec4u,
    @location(6) weights:vec4f,
    @location(7) mx:vec4f,
    @location(8) my:vec4f,
    @location(9) mz:vec4f,
    @location(10) mw:vec4f,
    @location(11) params:vec4f,
    @location(12) tint:vec4f,
}

struct Varyings {
    @builtin(position) clip:vec4f,
    @location(0) world:vec3f,
    @location(1) normal:vec3f,
    @location(2) uv:vec2f,
    @location(3) finish:vec2f,
    @location(4) color:vec4f,
    @location(5) local:vec3f,
    @location(6) @interpolate(flat) params:vec4f,
    @location(7) @interpolate(flat) tint:vec4f,
    @location(8) tangent:vec4f,
}

fn transform(v:Vertex) -> mat4x4f {
    let model=mat4x4f(v.mx,v.my,v.mz,v.mw);
    if all(v.joints==vec4u(0u)) {return model;}
    let joints=v.joints+vec4u(u32(v.params.w));
    let skin=scene.bones[joints.x]*v.weights.x + scene.bones[joints.y]*v.weights.y
        + scene.bones[joints.z]*v.weights.z + scene.bones[joints.w]*v.weights.w;
    return model*skin;
}

fn shadow_vertex(v:Vertex,i:u32)->vec4f {
    let pose=transform(v);
    // Smoothed surfaces still cast shadows from the sun-facing facets only.
    if (v.params.x== -11. || v.params.x== -13.) && dot((pose*v.weights).xyz,scene.sun.xyz)<=0. {
        return vec4f(0.,0.,2.,1.);
    }
    return scene.light[i]*pose*vec4f(v.position,1.);
}
@vertex fn shadow0(v:Vertex)->@builtin(position) vec4f {
    return shadow_vertex(v,0u);
}
@vertex fn shadow1(v:Vertex)->@builtin(position) vec4f {
    return shadow_vertex(v,1u);
}
@vertex fn shadow2(v:Vertex)->@builtin(position) vec4f {
    return shadow_vertex(v,2u);
}
@vertex fn shadow3(v:Vertex)->@builtin(position) vec4f {
    return shadow_vertex(v,3u);
}

@vertex fn world_vs(v:Vertex)->Varyings {
    let model=transform(v);
    let at=model*vec4f(v.position,1.);
    var n=normalize((model*vec4f(v.normal,0.)).xyz);
    if v.params.x== -7. {
        // The same mesh is stretched into both low hills and high ridges.
        let scales=vec3f(dot(v.mx.xyz,v.mx.xyz),dot(v.my.xyz,v.my.xyz),dot(v.mz.xyz,v.mz.xyz));
        n=normalize((model*vec4f(v.normal/scales,0.)).xyz);
    }
    var world=at.xyz;
    var clip=scene.projection*at;
    // The hand has its own fixed projection, independent of the world FOV.
    if v.params.y==1. || v.params.y==2. {
        n=(scene.camera*vec4f(n,0.)).xyz;
        world=(scene.camera*at).xyz;
        clip=vec4f(at.xy*vec2f(0.75,1.33333),(-at.z-0.04)*0.07,-at.z);
    } else if v.params.y==3. {
        clip=vec4f(at.xy,0.5-at.z*0.1,1.);
    } else if v.params.y==4. {
        // The build overlay also marks missing panels, in front of the solid wood.
        clip.z=0.;
    }
    // On static district meshes the weight attribute contains the tangent frame.
    var tangent=vec4f((model*vec4f(v.weights.xyz,0.)).xyz,v.weights.w);
    if v.params.x== -13. {
        // Timber has no normal map. Interpolate the shadow offset in this
        // slot before the two-sided lighting pass flips the visible normal.
        tangent=vec4f(n*(2.*(1.-max(0.,dot(n,-scene.sun.xyz)))),0.);
    }
    return Varyings(clip,world,n,v.uv,v.finish,v.color,v.position,v.params,v.tint,tangent);
}

struct Sky {
    @builtin(position) clip:vec4f,
    @location(0) dir:vec3f,
}

@vertex fn sky_vs(@builtin(vertex_index) i:u32)->Sky {
    let xy=vec2f(f32((i<<1u)&2u),f32(i&2u))*2.-1.;
    let far=scene.inv_projection*vec4f(xy,0.5,1.);
    return Sky(vec4f(xy,1.,1.),far.xyz-scene.eye.xyz*far.w);
}

// Assets/dusk.gdshader
@fragment fn sky_fs(input:Sky)->@location(0) vec4f {
    let d=normalize(input.dir);
    let h=max(0.,d.y);
    var sky=mix(vec3f(0.814,0.594,0.575),vec3f(0.267,0.338,0.527),smoothstep(0.,0.32,h));
    sky=mix(sky,vec3f(0.025,0.055,0.18),smoothstep(0.22,0.85,h));
    let p=d.xz/max(h+0.15,0.01);
    let wave=sin(p.x*3.+sin(p.y*4.))*0.045;
    let glow=exp(-abs(h-0.48+wave)*19.);
    sky+=glow*vec3f(0.025,0.039,0.081);
    let m=distance(d,normalize(vec3f(0.65,0.39,-0.75)));
    sky+=vec3f(0.97,0.78,0.44)*(1.-smoothstep(0.043,0.045,m))+vec3f(0.095*exp(-m*6.));
    let s=floor(p*95.);
    if h>0.24 && fract(sin(dot(s,vec2f(63.12,35.14)))*4381.5)>0.998 {sky+=vec3f(0.46);}
    let fog=scene.atmosphere.w;
    let amount=select(select(0.07,0.065,fog<0.008),0.04,fog<0.004);
    return vec4f(mix(sky,scene.atmosphere.rgb,select(amount,1.,fog>0.2)),1.);
}

// Maps/blizzard.gdshader. Three translucent veils share one world-space gust.
fn blizzard(world:vec3f,time:f32)->vec4f {
    let x=world.x+world.z;
    let y=world.y;
    let gust=sin(x*0.31+y*0.63-time*2.)+sin(x*0.61-y*0.45-time*3.1);
    let p=vec2f(x*0.59-time*6.,y*2.7+x*0.32+time*3.);
    let seed=fract(sin(dot(floor(p),vec2f(23.61,74.19)))*4287.);
    let flakes=step(0.87,seed)*(1.-smoothstep(0.06,0.3,length(fract(p)-vec2f(0.5))));
    let color=mix(vec3f(0.48,0.69,0.91),vec3f(0.98,1.,1.),0.49+gust*0.13+flakes*0.24);
    let alpha=(0.57+0.09*gust+flakes*0.18)*(1.-smoothstep(24.,55.,y+gust*3.));
    return vec4f(color,alpha);
}

fn wardrobe(v:Varyings,pixel:vec3f,n:vec3f,view:vec3f,uv_dx:vec2f,uv_dy:vec2f)->vec3f {
    var p=pixel;
    let frame=i32(v.tint.w);
    if v.params.x==105. && frame>0 {
        let size=vec2f(384.,256.);
        let scale=vec2f(1024.,512.);
        let roi=(v.uv*scale-vec2f(320.,184.))/size;
        let cell=vec2f(f32(frame%4),f32(frame/4));
        let border=min(roi,1.-roi)*size;
        let dx=uv_dx*(scale/size)*0.25;
        let dy=uv_dy*(scale/size)*0.25;
        let fade=smoothstep(8.,30.,min(border.x,border.y))*(1.-smoothstep(0.085,0.18,max(length(dx),length(dy))*4.));
        let drawing=textureSampleGrad(expressions,paint_sampler,(cell+clamp(roi,vec2f(0.),vec2f(1.)))*0.25,dx,dy).rgb;
        p=mix(p,drawing,fade);
    }
    if v.params.z>0.5 {
        let amount=smoothstep(0.04,0.18,p.r-p.b);
        p=mix(p,vec3f(0.05*p.r+0.11*p.g,0.41*p.r+0.45*p.g,0.88*p.r+0.16*p.b),amount);
    }
    let key=dot(n,normalize(vec3f(-0.48,0.78,0.44)));
    let rim=1.-abs(dot(n,view));
    var shade=mix(vec3f(0.64,0.62,0.81),vec3f(0.95,0.91,0.94),smoothstep(-0.28,-0.12,key));
    shade+=vec3f(0.14,0.11,0.075)*smoothstep(0.41,0.57,key);
    if v.params.x==105. {shade=mix(vec3f(1.),shade,0.52);}
    return p*shade+vec3f(0.07,0.10,0.135)*smoothstep(0.68,0.95,rim)*smoothstep(-0.36,0.74,n.y);
}

// Same dry brush plate and wrapped 4 by 2 surface atlas as the source materials.
fn brush(uv:vec2f,dx:vec2f,dy:vec2f)->vec3f {
    let plate=textureSampleGrad(gouache,paint_sampler,uv,dx,dy).rgb-vec3f(0.5);
    let edge=textureSampleGrad(gouache,paint_sampler,uv.yx*2.71,dx.yx*2.71,dy.yx*2.71).g-0.5;
    return vec3f(plate.r*0.52+plate.g*0.12+plate.b*0.03,plate.g,edge);
}

fn lay_paint(base:vec3f,stroke:vec3f,light:f32,strength:f32)->vec3f {
    let value=dot(base,vec3f(0.27,0.59,0.14));
    let pigment=mix(vec3f(value),base,1.06);
    let plane=smoothstep(-0.025,0.16,light+stroke.x*0.13);
    let shadow=vec3f(0.76,0.78,0.95)*pigment+vec3f(0.016,0.01,0.042);
    let sun=vec3f(1.045,1.01,0.966)*pigment+vec3f(0.017,0.01,0.006);
    var wash=mix(shadow,sun,plane);
    wash+=stroke.x*(pigment*0.245+vec3f(0.083,0.065,0.044));
    wash+=stroke.y*vec3f(0.025,0.017,-0.01)+vec3f(0.015*smoothstep(0.214,0.285,stroke.z)*smoothstep(0.07,0.55,light));
    return clamp(mix(base,wash,strength),vec3f(0.012,0.012,0.026),vec3f(1.));
}

fn shadow_uv(point:vec3f, cascade:u32) -> vec3f {
    let light = scene.light[cascade]*vec4f(point,1.);
    let origin = vec2f(f32(cascade%2u),f32(cascade/2u))*0.5;
    return vec3f(origin+light.xy*vec2f(0.25,-0.25)+vec2f(0.25),light.z);
}

fn visibility(point:vec3f)->f32 {
    if scene.texel.x>0. {return town_shadow(point,shadow_offset(vec3f(0.,1.,0.)));}
    let uv=shadow_uv(point,0u);
    if any(uv.xy<vec2f(0.)) || any(uv.xy>vec2f(0.5)) {return 1.;}
    return textureSampleCompareLevel(shadow_map,shadow_sampler,uv.xy,uv.z-0.0007);
}

fn lamps_near(point:vec3f,n:vec3f,count:u32,paint:vec3f,f0:vec3f,roughness:f32)->vec3f {
    var radiance=vec3f(0.);
    for (var i=0u; i<count; i++) {
        let lamp=scene.lights[i];
        let direction=lamp.position_range.xyz-point;
        let r=lamp.position_range.w;
        let d2=dot(direction,direction);
        if d2<r*r {
            let d=max(0.001,sqrt(d2));
            let fade=1.-pow(d/r,4.);
            let flux=fade*fade*pow(max(d,0.5),-lamp.color_attenuation.w);
            let l=direction/d;
            var color=paint;
            if roughness>0. {
                color+=highlight(n,normalize(scene.eye.xyz-point),l,f0,roughness);
            }
            radiance+=color*lamp.color_attenuation.rgb*flux*max(0.,dot(n,l));
        }
    }
    return radiance;
}

fn lamplight(point:vec3f,n:vec3f)->vec3f {
    return lamps_near(point,n,u32(scene.eye.w),vec3f(1.),vec3f(0.),0.);
}

fn drift_hash(p:vec2f)->f32 {
    var q=fract(p.xyx*0.1031);
    q+=vec3f(dot(q,q.yzx+33.33));
    return fract((q.x+q.y)*q.z);
}

fn drift(p:vec2f)->f32 {
    let f=fract(p);
    let i=floor(p);
    let t=f*f*(3.-2.*f);
    return mix(mix(drift_hash(i),drift_hash(i+vec2f(1.,0.)),t.x),
        mix(drift_hash(i+vec2f(0.,1.)),drift_hash(i+1.),t.x),t.y);
}

fn district_snow(p:vec2f,stroke:vec3f)->vec3f {
    let n=drift(p*0.67)+drift(p*2.7)*0.4+drift(p*0.158)*1.6;
    var snow=mix(vec3f(0.62,0.67,0.81),vec3f(0.99,0.97,1.),n*0.31);
    let center=select(select(vec2f(120.,-26.),vec2f(40.,22.),p.x<80.),
        select(vec2f(-40.,-20.),vec2f(-120.,34.),p.x< -80.),p.x<0.);
    let yard=p-center;
    let ridge=drift(p*0.29)-0.5;
    let lane=abs(yard.y+sin(yard.x*0.23)*2.1+ridge);
    let trail=abs(abs(yard.x+ridge*2.)-27.);
    let path=min(min(lane,trail),abs(length(yard)-9.));
    snow*=mix(vec3f(0.79,0.81,0.88),vec3f(1.),smoothstep(1.3,3.65,path+n*0.37));
    snow*=1.-0.12*(1.-smoothstep(0.06,0.18,abs(trail-0.8)))*smoothstep(0.85,1.4,n);
    return lay_paint(snow,stroke,n*0.23-0.13,0.65);
}

fn linear_rgb(rgb:vec3f)->vec3f {
    return select(pow((rgb+0.055)/1.055,vec3f(2.4)),rgb/12.92,rgb<=vec3f(0.04045));
}

fn srgb_rgb(rgb:vec3f)->vec3f {
    return select(1.055*pow(max(rgb,vec3f(0.)),vec3f(1./2.4))-0.055,rgb*12.92,rgb<=vec3f(0.0031308));
}

fn shadow_offset(normal:vec3f)->vec3f {
    let cosine=clamp(dot(normal,scene.sun.xyz),0.,1.);
    return normal*(2.*sqrt(1.-cosine*cosine));
}

fn town_shadow(point:vec3f,offset:vec3f)->f32 {
    let z=-dot(point-scene.eye.xyz,scene.camera[2].xyz);
    if z>=scene.split.w {return 1.;}
    let index=select(select(0u,1u,z>scene.split.x),select(2u,3u,z>scene.split.z),z>scene.split.y);
    let texel=scene.texel[index];
    let sample_point=point+offset*texel+scene.sun.xyz*texel*0.4;
    let shadow=shadow_uv(sample_point,index);
    let scale=0.65/f32(textureDimensions(shadow_map).x);
    let dx=vec2f(scale,0.);
    let dy=dx.yx;
    let a=textureSampleCompareLevel(shadow_map,shadow_sampler,shadow.xy-dx-dy,shadow.z);
    let b=textureSampleCompareLevel(shadow_map,shadow_sampler,shadow.xy+dx-dy,shadow.z);
    let c=textureSampleCompareLevel(shadow_map,shadow_sampler,shadow.xy-dx+dy,shadow.z);
    let e=textureSampleCompareLevel(shadow_map,shadow_sampler,shadow.xy+dx+dy,shadow.z);
    return mix((a+b+c+e)*0.25,1.,smoothstep(scene.split.w*0.8,scene.split.w,z));
}

// GGX highlights of the low sun on the painted metal and the radar masts.
fn highlight(n:vec3f,view:vec3f,l:vec3f,f0:vec3f,roughness:f32)->vec3f {
    let h=normalize(l+view);
    let nv=max(0.001,dot(n,view));
    let nl=max(0.001,dot(n,l));
    let nh=clamp(dot(n,h),0.,1.);
    let lh=clamp(dot(l,h),0.,1.);
    let alpha=max(0.005,roughness*roughness);
    let d=alpha/(1.+nh*nh*(alpha*alpha-1.));
    let visibility=0.5/mix(2.*nv*nl,nv+nl,alpha);
    let f=f0+(vec3f(1.)-f0)*pow(1.-lh,5.);
    return f*(visibility*d*d);
}

fn town_light(point:vec3f,n:vec3f,offset:vec3f,pigment:vec3f,emission:vec3f,ao:f32,
              material:vec3f,lamp_count:u32,fog:f32)->vec4f {
    let albedo=linear_rgb(pigment);
    let ambient=linear_rgb(vec3f(0.72,0.79,1.))*0.32;
    let sun=linear_rgb(vec3f(1.,0.79,0.76))*0.43;
    let scatter=linear_rgb(scene.atmosphere.rgb);
    let light_ao=mix(1.,ao,0.27);
    var paint=albedo;
    var reflected=vec3f(0.);
    var specular=vec3f(0.);
    var f0=vec3f(0.);
    if material.x>0. {
        let view=normalize(scene.eye.xyz-point);
        let roughness=material.y;
        let metallic=material.z;
        f0=mix(vec3f(0.08*material.x*material.x),albedo,metallic);
        let rim=pow(1.-clamp(dot(view,n),0.,1.),5.);
        let sky=linear_rgb(mix(vec3f(0.814,0.594,0.575),vec3f(0.267,0.338,0.527),
                      smoothstep(-roughness*0.4,0.32+roughness*0.4,reflect(-view,n).y)));
        reflected=sky*(f0+max(vec3f(1.-roughness)-f0,vec3f(0.))*rim)*(1.-0.5*roughness);
        paint*=1.-metallic;
        specular=highlight(n,view,scene.sun.xyz,f0,roughness);
    }
    let lamps=lamps_near(point,n,lamp_count,paint,f0,material.y);
    let indirect=(paint*ambient+reflected)*ao+lamps*light_ao+linear_rgb(emission);
    let direct=town_shadow(point,offset)*max(0.,dot(n,scene.sun.xyz));
    let diffuse=(paint+specular)*sun*direct*(1.-fog)*light_ao;
    // The compatibility renderer adds its shadowed sun pass after encoding
    // the base pass for display. Only the base pass includes scattered light.
    return vec4f(srgb_rgb(mix(indirect,scatter,fog))+srgb_rgb(diffuse),1.);
}

@fragment fn world_fs(v:Varyings, @builtin(front_facing) front:bool)->@location(0) vec4f {
    let tile=v.params.x;
    let in_world=v.params.y==0.;
    let icon=v.params.y==3.;
    let close=!in_world && !icon;
    let painted=tile<0.;
    let n=normalize(v.normal);
    let view=select(normalize(scene.eye.xyz-v.world),vec3f(0.,0.,1.),icon);
    let coords=select(select(v.world.zy,v.world.xy,abs(n.z)>0.65),v.world.xz,abs(n.y)>0.65);
    let metres=select(coords*0.5,v.uv,painted);
    let dx=dpdx(metres);
    let dy=dpdy(metres);
    let uv_dx=dpdx(v.uv);
    let uv_dy=dpdy(v.uv);
    let terrain=select(v.world*select(0.21,0.43,tile== -13.),vec3f(v.world.x,0.,v.world.z)*0.27,tile== -7.);
    let local=select(v.local*select(select(0.20,0.41,painted),1.64,close),terrain,tile<= -6.);
    let brush_uv=vec2f(local.x-0.62*local.z,local.y+0.54*local.z+0.23*local.x);
    let brush_dx=dpdx(brush_uv);
    let brush_dy=dpdy(brush_uv);
    // Reveal the world through Polar's aperture. Keep the rim and the rear bevel.
    if tile== -1. && v.params.y==1. && v.params.z>0. && v.local.z<0.3025
        && length(v.local.xy-vec2f(0.,0.226)) < (0.45-v.local.z)*0.558*v.params.z {
        discard;
    }
    if tile== -2. {return v.tint;}
    // The indexed district meshes use clockwise winding.
    if tile== -6. && front {discard;}
    // The cable hides the back of the wider sleeve, leaving a white outline.
    if tile== -5. {
        if front {discard;}
        return vec4f(1.);
    }
    if tile== -8. {
        return vec4f(0.12,0.15,0.29,0.34*(1.-smoothstep(0.42,1.,length(v.uv*2.-1.))));
    }
    if tile== -9. {
        let gradient=v.tint.zw*0.5;
        return textureSampleGrad(labels,paint_sampler,v.tint.xy+v.uv*v.tint.zw,uv_dx*gradient,uv_dy*gradient);
    }
    if tile== -10. {return blizzard(v.world,v.params.z);}
    let fog=select(0.,1.-exp(-distance(scene.eye.xyz,v.world)*scene.atmosphere.w),in_world);
    if tile== -11. {
        let normal=select(n,-n,front);
        return town_light(v.world,normal,shadow_offset(normal),srgb_rgb(v.color.rgb),vec3f(0.),1.,
                          vec3f(0.5,0.91,0.),u32(scene.eye.w),fog);
    }
    if tile== -12. {
        return vec4f(mix(srgb_rgb(v.color.rgb),scene.atmosphere.rgb,fog),1.);
    }
    if tile== -13. {
        // Maps/timber.gdshader. UVs follow the local board, wear follows the world.
        let p=v.uv*vec2f(.5,3.);
        let seam=min(fract(p.y),1.-fract(p.y));
        let board=fract(sin(floor(p.y)*35.21)*179.);
        let grain=sin(77.*p.y+sin(p.x*8.+board)*1.6);
        let post=1.-smoothstep(.032,.045,abs(fract(p.x+.5)-.5));
        var wood=mix(vec3f(.47,.25,.19),vec3f(.8,.53,.31),board*.57+.3+grain*.07);
        wood*=mix(.48,1.,smoothstep(.01,.07,seam));
        wood=mix(wood,vec3f(.42,.23,.17),post);
        let bolt=length(vec2f((fract(p.x+.5)-.5)*6.,fract(p.y)-.5));
        if bolt<.066 {wood=vec3f(.85,.78,.61);}
        wood=lay_paint(wood,brush(brush_uv,brush_dx,brush_dy),.06,.81);
        return town_light(v.world,select(n,-n,front),v.tangent.xyz,wood,vec3f(0.),1.,
                          vec3f(.5,1.,0.),u32(scene.eye.w),fog);
    }
    let haze=scene.atmosphere.rgb+select(vec3f(0.),vec3f(0.19,0.15,0.19),scene.atmosphere.w<0.008);
    if tile== -7. {
        var snow=district_snow(v.world.xz,brush(brush_uv,brush_dx,brush_dy));
        if v.params.z>0.5 {
            let edge=abs(fract(v.world.xz/2.7)*2.7-vec2f(1.35));
            let fade=1.-smoothstep(8.,23.,distance(scene.eye.xyz,vec3f(v.world.x,0.,v.world.z)));
            let grid=1.-smoothstep(0.012,0.036,min(edge.x,edge.y));
            let joint=1.-smoothstep(0.065,0.105,max(edge.x,edge.y));
            snow*=1.-fade*(0.135*grid+0.17*joint);
        }
        return town_light(v.world,n,shadow_offset(n),snow,vec3f(0.),1.,vec3f(0.),u32(scene.sun.w),fog);
    }
    if tile>=100. {
        let p=textureSampleGrad(cloth,paint_sampler,v.uv,i32(tile)-100,uv_dx,uv_dy).rgb;
        return vec4f(mix(wardrobe(v,p,n,view,uv_dx,uv_dy),haze,fog),1.);
    }
    if tile== -4. {
        let direct=max(0.,dot(n,vec3f(-0.365,0.629,0.686)))*visibility(v.world);
        let sky=vec3f(0.477,0.519,0.618)+vec3f(0.743,0.615,0.497)*direct;
        let base=pow(max(v.color.rgb,vec3f(0.)),vec3f(0.45455));
        // Grazing light on the snow and indirect fill under the tree boughs.
        let rim=pow(1.-clamp(dot(n,view),0.,1.),5.);
        let reflected=0.48*direct*rim+0.14*max(0.,-n.y);
        return vec4f(mix(base*(sky+lamplight(v.world,n)+vec3f(reflected)),haze,fog),1.);
    }
    let atlas=(vec2f(f32(i32(tile)%8),floor(tile/8.))+fract(coords*0.72))/8.;
    var base=select(textureSampleLevel(polar,tile_sampler,atlas,0.).rgb,pow(max(v.color.rgb,vec3f(0.)),vec3f(0.45455)),painted);
    if tile==64. {
        let p=v.world.xz;
        let path=smoothstep(0.6,2.,abs(abs(p.y)-6.9));
        let track=smoothstep(0.06,0.19,abs(abs(abs(p.y)-6.9)-0.77));
        let fleck=textureSampleGrad(gouache,paint_sampler,p*0.34,dx*0.68,dy*0.68).r;
        let churn=step(0.73,fleck)*(1.-path);
        base=mix(vec3f(0.697,0.757,0.835),vec3f(0.864,0.903,0.97),path);
        base+=vec3f(0.029*fleck-0.046*(1.-track)-0.05*churn);
    }
    if tile==34. {
        let p=v.world.xz;
        let stripe=1.-smoothstep(0.045,0.085,abs(length(p)-2.5));
        base=mix(vec3f(0.54,0.724,0.827),base,0.28);
        if abs(p.x)<12. && abs(p.y)<5.1 {
            base=mix(base,vec3f(0.56,0.28,0.31),0.69*max(stripe,1.-smoothstep(0.062,0.098,abs(p.x))));
        }
    }
    let slot=select(select(select(3.,2.,tile==13.),0.,tile==4. || tile==44. || tile==64.),7.,tile==34.);
    let finish=select(vec2f((slot+0.5)/8.,0.5),v.finish,painted);
    let id=clamp(floor(finish.x*8.),0.,7.);
    let grid=vec2f(4.,2.);
    let texel=(vec2f(f32(i32(id)%4),floor(id/4.))+vec2f(0.03125)+fract(metres)*0.9375)/grid;
    let span=480.*max(length(dx),length(dy));
    let detail=1.-smoothstep(8.,32.,span);
    let footprint=(0.9375/grid)*min(1.,12./max(span,0.001));
    let stain=textureSampleGrad(surface_color,paint_sampler,texel,dx*footprint,dy*footprint).rgb;
    let orm=textureSampleGrad(surface_orm,paint_sampler,texel,dx*footprint,dy*footprint).rgb;
    let bump=textureSampleGrad(surface_normal,paint_sampler,texel,dx*footprint,dy*footprint).rgb;
    let rim=smoothstep(0.7,1.,finish.y);
    let shelter=smoothstep(0.17,0.5,finish.y);
    let wash=mix(vec3f(1.),stain/0.91,detail);
    if tile== -6. {base=v.color.rgb;}
    base=base*wash*mix(vec3f(0.87,0.89,0.97),vec3f(1.),shelter)*mix(1.,orm.x,0.34)+rim*(0.022+0.025*orm.b)*wash;
    if tile== -6. {
        let daylight=smoothstep(-0.32,0.9,n.y);
        let ao=smoothstep(-0.2,1.35,v.world.y);
        let pigment=lay_paint(base,brush(brush_uv,brush_dx,brush_dy),dot(n,normalize(vec3f(-0.52,0.8,0.42))),0.87);
        let shade=(vec3f(0.79,0.81,0.9)+daylight*vec3f(0.21,0.19,0.1))*(0.8+0.2*ao);
        let glow=(1.-v.color.a)*vec3f(0.96,0.8,0.62);
        let tangent=normalize(v.tangent.xyz);
        let binormal=cross(n,tangent)*v.tangent.w;
        let xy=bump.xy*2.-1.;
        let mapped=n*sqrt(max(0.,1.-dot(xy,xy)))+tangent*xy.x+binormal*xy.y;
        let normal=normalize(mix(n,mapped,detail*0.73));
        return town_light(v.world,normal,shadow_offset(normal),pigment*shade,pigment*glow,orm.r,
                          vec3f(0.27,orm.g,orm.b*0.53),u32(scene.eye.w),fog);
    }
    let light=dot(n,normalize(vec3f(-0.44,0.75,0.49)));
    base=lay_paint(base,brush(brush_uv,brush_dx,brush_dy),light,select(0.66,0.78,close));
    let direct=visibility(v.world)*max(0.,dot(n,vec3f(-0.365,0.629,0.686))+(bump.x-bump.y)*detail*0.73);
    var illumination=vec3f(0.477,0.519,0.618)*orm.r+vec3f(0.743,0.615,0.497)*direct;
    if in_world {
        illumination+=lamplight(v.world,n);
    }
    let glow=smoothstep(0.72,0.86,base.r)*smoothstep(0.42,0.56,base.g)*(1.-smoothstep(0.44,0.55,base.b));
    var color=base*(illumination+vec3f(0.04+0.69*glow));
    if tile== -1. {
        var shade=mix(vec3f(0.79,0.81,0.94),vec3f(1.,0.992,1.),smoothstep(-0.7,0.93,light));
        if v.params.y==2. {
            let c=cos(-0.84035);
            let s=sin(-0.84035);
            let p=vec3f(c*v.local.x+s*v.local.z,v.local.y,c*v.local.z-s*v.local.x);
            let palm=smoothstep(0.018,0.104,p.x);
            let thumb=1.-smoothstep(0.032,0.096,length(p-vec3f(0.058,0.093,0.017)));
            shade*=1.-0.39*palm-0.32*thumb;
        }
        // The equipment viewports have their own world without the park's sun.
        color=base*(shade*0.91+select(illumination*0.08,vec3f(0.),icon));
    }
    return vec4f(mix(color,haze,fog),1.);
}
