shader_type spatial;
render_mode diffuse_lambert, specular_disabled, cull_disabled;
uniform sampler2D atlas : source_color, filter_nearest, repeat_enable;
uniform int tile=-1;
uniform float wobble=0.12;
uniform vec3 tint:source_color=vec3(1.);
uniform bool painted=false;
uniform bool retro=false;
uniform bool close_up=false;
varying vec3 affine;
varying vec3 world;
varying float distance_to_eye;
void vertex(){
	vec4 view=MODELVIEW_MATRIX*vec4(VERTEX,1.);
	vec4 clip=PROJECTION_MATRIX*view;
	if(close_up){
		clip.xy=view.xy*vec2(0.75,sign(PROJECTION_MATRIX[1][1])*1.33333);
	}
	distance_to_eye=length(view.xyz);
	world=(MODEL_MATRIX*vec4(VERTEX,1.)).xyz;
	float w=max(0.01,clip.w);
	vec2 pixel=clip.xy/w*vec2(320.,180.);
	if(retro)clip.xy=mix(pixel,floor(pixel+.5),close_up ? .1 : wobble)*w/vec2(320.,180.);
	if(close_up){clip.z=mix(clip.z,clip.w,.93);}
	POSITION=clip;
	affine=vec3(UV*w,w);
}
void fragment(){
	vec2 uv=retro?mix(UV,affine.xy/max(affine.z,.01),.28):UV;
	if(tile>=0 && tile<64){
		vec3 n=abs((INV_VIEW_MATRIX*vec4(NORMAL,0.)).xyz);
		vec2 p=n.y>.65?world.xz:(n.z>.65?world.xy:world.zy);
		uv=(vec2(float(tile%8),float(tile/8))+fract(p*.72))/8.;
	}
	vec3 base=painted?pow(max(COLOR.rgb,vec3(0.)),vec3(.45455)):texture(atlas,uv).rgb*tint;
	if(tile==64){
		vec2 p=floor(world.xz*6.)/6.;
		float path=smoothstep(.6,2.,abs(abs(p.y)-6.9));
		float track=smoothstep(.06,.19,abs(abs(abs(p.y)-6.9)-.77));
		float fleck=fract(sin(dot(p,vec2(12.574,31.782)))*4091.);
		float churn=step(.73,fleck)*(1.-path);
		base=mix(vec3(.697,.757,.835),vec3(.864,.903,.97),path);
		base-=.046*(1.-track)+.05*churn;
		base+=.029*fleck;
	}
	if(tile==34){
		vec2 p=world.xz;
		float stripe=1.-smoothstep(.045,.085,abs(length(p)-2.5));
		base=mix(vec3(.54,.724,.827),base,.28);
		if(abs(p.x)<12. && abs(p.y)<5.1)base=mix(base,vec3(.56,.28,.31),.69*max(stripe,1.-smoothstep(.062,.098,abs(p.x))));
	}
	float dither=mod(dot(floor(FRAGCOORD.xy),vec2(2.,3.))+mod(floor(FRAGCOORD.x),2.)*mod(floor(FRAGCOORD.y),2.),5.)*.004;
	ALBEDO=retro?floor((base+dither)*45.)/45.:base;
	float glow=step(.73,base.r)*step(.38,base.g)*(1.-step(.48,base.b));
	EMISSION=base*(glow*.69+.04);
	if(painted){
		vec3 n=normalize((INV_VIEW_MATRIX*vec4(NORMAL,0.)).xyz);
		float key=dot(n,normalize(vec3(-.44,.75,.49)));
		vec3 shade=mix(vec3(.64,.66,.79),vec3(1.,.992,1.),smoothstep(-.7,.93,key));
		EMISSION=base*shade*.91;
		ALBEDO*=.08;
	}
	ROUGHNESS=1.;
}