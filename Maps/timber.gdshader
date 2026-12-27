shader_type spatial;
render_mode cull_disabled, diffuse_lambert;
#include "res://Assets/gouache.gdshaderinc"
varying vec3 world;
void vertex(){world=(MODEL_MATRIX*vec4(VERTEX,1.)).xyz;}
void fragment(){
	vec2 p=UV*vec2(.5,3.);
	float seam=min(fract(p.y),1.-fract(p.y));
	float board=fract(sin(floor(p.y)*35.21)*179.);
	float grain=sin(77.*p.y+sin(p.x*8.+board)*1.6);
	float post=1.-smoothstep(.032,.045,abs(fract(p.x+.5)-.5));
	vec3 base=mix(vec3(.47,.25,.19),vec3(.8,.53,.31),board*.57+.3+grain*.07);
	base*=mix(.48,1.,smoothstep(.01,.07,seam));
	base=mix(base,vec3(.42,.23,.17),post);
	float bolt=length(vec2((fract(p.x+.5)-.5)*6.,fract(p.y)-.5));
	if(bolt<.066)base=vec3(.85,.78,.61);
	base=lay_paint(base,brush_at(world*.43),.06,.81);
	ALBEDO=OUTPUT_IS_SRGB?base:pow(base,vec3(2.2));
}
