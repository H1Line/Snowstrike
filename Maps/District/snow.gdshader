shader_type spatial;
render_mode specular_disabled;
#include "res://Assets/gouache.gdshaderinc"
uniform bool build_grid=false;
varying vec2 world;
float hash(vec2 p){
	vec3 q=fract(p.xyx*.1031);
	q+=dot(q,q.yzx+33.33);
	return fract((q.x+q.y)*q.z);
}
float noise(vec2 p){
	vec2 f=fract(p),i=floor(p);
	f=f*f*(3.-2.*f);
	return mix(mix(hash(i),hash(i+vec2(1,0)),f.x),mix(hash(i+vec2(0,1)),hash(i+1.),f.x),f.y);
}
void vertex(){world=(MODEL_MATRIX*vec4(VERTEX,1.)).xz;}
void fragment(){
	vec2 p=world;
	vec3 stroke=brush_at(vec3(p.x,0.,p.y)*.27);
	float n=noise(p*.67)+noise(p*2.7)*.4+noise(p*.158)*1.6;
	vec3 snow=mix(vec3(.62,.67,.81),vec3(.99,.97,1.),n*.31);
	vec2 centre=p.x < -80. ? vec2(-120.,34.) : p.x < 0. ? vec2(-40.,-20.) : p.x < 80. ? vec2(40.,22.) : vec2(120.,-26.);
	vec2 yard=p-centre;
	float drift=noise(p*.29)-.5;
	float lane=abs(yard.y+sin(yard.x*.23)*2.1+drift);
	float trail=abs(abs(yard.x+drift*2.)-27.);
	float path=min(min(lane,trail),abs(length(yard)-9.));
	snow*=mix(vec3(.79,.81,.88),vec3(1.),smoothstep(1.3,3.65,path+n*.37));
	snow*=1.-.12*(1.-smoothstep(.06,.18,abs(trail-.8)))*smoothstep(.85,1.4,n);
	snow=lay_paint(snow,stroke,n*.23-.13,.65);
	if(build_grid){
		vec2 edge=abs(mod(p,2.7)-1.35);
		float fade=1.-smoothstep(8.,23.,distance(CAMERA_POSITION_WORLD,vec3(p.x,0.,p.y)));
		float grid=1.-smoothstep(.012,.036,min(edge.x,edge.y));
		float joint=1.-smoothstep(.065,.105,max(edge.x,edge.y));
		snow*=1.-fade*(.135*grid+.17*joint);
	}
	ALBEDO=OUTPUT_IS_SRGB?snow:pow(snow,vec3(2.2));
}
