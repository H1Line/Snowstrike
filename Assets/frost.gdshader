shader_type spatial;
render_mode diffuse_lambert, cull_disabled;
#include "res://Assets/gouache.gdshaderinc"
#include "res://Assets/surfaces.gdshaderinc"
varying vec3 local;
uniform sampler2D atlas : source_color, filter_nearest, repeat_enable;
uniform int tile=-1;
uniform vec3 tint:source_color=vec3(1.);
uniform bool painted=false;
uniform bool close_up=false;
uniform float eye_relief=0.;
uniform bool held_snow=false;
uniform mat3 grip_basis;
varying vec3 world;
void vertex(){
	local=VERTEX;
	vec4 view=MODELVIEW_MATRIX*vec4(VERTEX,1.);
	vec4 clip=PROJECTION_MATRIX*view;
	if(close_up){
		clip.xy=view.xy*vec2(0.75,sign(PROJECTION_MATRIX[1][1])*1.33333);
	}
	world=(MODEL_MATRIX*vec4(VERTEX,1.)).xyz;
	if(close_up){clip.z=mix(clip.z,clip.w,.93);}
	POSITION=clip;
}
void fragment(){
	// Polar's rear opening projects a cone along local -Z. Only remove parts
	// behind the glass within this cone, leaving the actual bevels in view.
	if(eye_relief>0. && local.z<.3025 && length(local.xy-vec2(0.,.226)) < (.45-local.z)*.558*eye_relief){
		discard;
	}
	vec2 uv=UV;
	if(tile>=0 && tile<64){
		vec3 n=abs((INV_VIEW_MATRIX*vec4(NORMAL,0.)).xyz);
		vec2 p=n.y>.65?world.xz:(n.z>.65?world.xy:world.zy);
		uv=(vec2(float(tile%8),float(tile/8))+fract(p*.72))/8.;
	}
	vec3 base=painted?pow(max(COLOR.rgb,vec3(0.)),vec3(.45455)):texture(atlas,uv).rgb*tint;
	if(tile==64){
		vec2 p=world.xz;
		float path=smoothstep(.6,2.,abs(abs(p.y)-6.9));
		float track=smoothstep(.06,.19,abs(abs(abs(p.y)-6.9)-.77));
		float fleck=texture(gouache,p*.34).r;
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
	vec3 face=normalize((INV_VIEW_MATRIX*vec4(NORMAL,0.)).xyz);
	float light=dot(face,normalize(vec3(-.44,.75,.49)));
	vec2 coords=abs(face.y)>.65 ? world.xz : (abs(face.z)>.65 ? world.xy : world.zy);
	float slot=tile==34?7.:(tile==13?2.:(tile==4||tile==44||tile==64?0.:3.));
	vec3 bump, orm;
	base=finish_surface(base,painted?UV:coords*.5,painted?UV2:vec2((slot+.5)/8.,.5),bump,orm);
	vec3 stroke=brush_at(local*(close_up?1.64:(tile>=0?.20:.41)));
	base=lay_paint(base,stroke,light,close_up?.78:.66);
	ALBEDO=base;
	float glow=smoothstep(.72,.86,base.r)*smoothstep(.42,.56,base.g)*(1.-smoothstep(.44,.55,base.b));
	EMISSION=base*(glow*.69+.04);
	if(tile==-2){
		float key=light;
		vec3 shade=mix(vec3(.79,.81,.94),vec3(1.,.992,1.),smoothstep(-.7,.93,key));
		if(held_snow){
			// Soft occlusion under the opposing pads, in wrist-local axes.
			vec3 p=grip_basis*local;
			float palm=smoothstep(.018,.104,p.x);
			float thumb=1.-smoothstep(.032,.096,length(p-vec3(.058,.093,.017)));
			shade*=1.-.39*palm-.32*thumb;
		}
		EMISSION=base*shade*.91;
		ALBEDO*=.08;
	}
	NORMAL_MAP = bump;
	NORMAL_MAP_DEPTH = .73;
	AO = orm.r;
	AO_LIGHT_AFFECT = .27;
	ROUGHNESS = orm.g;
	METALLIC = orm.b*.53;
	SPECULAR = .27;
}