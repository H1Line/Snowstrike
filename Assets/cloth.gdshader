shader_type spatial;
render_mode unshaded, cull_back;
#include "res://Assets/gouache.gdshaderinc"
varying vec3 local;
uniform sampler2D atlas : source_color, filter_nearest;
uniform bool close_up=false;
uniform int team=0;
varying vec3 smooth_normal;
void vertex(){
	local=VERTEX;
	vec2 a=(UV2-.5)*vec2(TAU,PI);
	vec3 radial=vec3(cos(a.x)*cos(a.y),sin(a.y),sin(a.x)*cos(a.y));
	smooth_normal=MODELVIEW_NORMAL_MATRIX*radial;
	vec4 view=MODELVIEW_MATRIX*vec4(VERTEX,1.);
	vec4 clip=PROJECTION_MATRIX*view;
	if(close_up){
		clip.xy=view.xy*vec2(.75,sign(PROJECTION_MATRIX[1][1])*1.33333);
		clip.z=mix(clip.z,clip.w,.93);
	}
	POSITION=clip;
}
void fragment(){
	vec3 n=normalize(mix(NORMAL,smooth_normal,.68));
	vec3 albedo=texture(atlas,UV).rgb;
	float tile=floor(UV.x*8.)+8.*floor(UV.y*8.);
	float key=dot(n,normalize(vec3(-.44,.72,.56)));
	vec3 stroke=brush_at(local*1.82);
	if(tile==8.)albedo=team==0?vec3(.70,.24,.175):vec3(.105,.416,.75);
	if(tile==36.)albedo=vec3(.141,.136,.235);
	if(tile==62.)albedo=team==0?vec3(.98,.56,.27):vec3(.31,.77,.96);
	albedo=lay_paint(albedo,stroke,key,.84);
	vec3 tone=mix(vec3(.69,.66,.76),vec3(.99,.97,.99),smoothstep(.06,.14,key));
	tone+=.07*max(key,0.);
	vec3 rim=vec3(.21,.17,.13)*smoothstep(.74,.97,key);
	ALBEDO=albedo*tone+rim*.34;
}