shader_type spatial;
render_mode diffuse_lambert;
#include "res://Assets/gouache.gdshaderinc"
#include "res://Assets/surfaces.gdshaderinc"
varying vec3 world;
varying vec3 up;
void vertex() {
	world = (MODEL_MATRIX * vec4(VERTEX,1.)).xyz;
	up = MODEL_NORMAL_MATRIX * NORMAL;
}
void fragment() {
	vec3 bump, orm;
	vec3 base = finish_surface(COLOR.rgb,UV,UV2,bump,orm);
	vec3 stroke=brush_at(world*.21);
	base=lay_paint(base,stroke,dot(up,normalize(vec3(-.52,.8,.42))),.87);
	float daylight = smoothstep(-.32,.9,up.y);
	float ao = smoothstep(-.2,1.35,world.y);
	float glow = 1.-COLOR.a;
	vec3 pigment = base * (vec3(.79,.81,.9)+daylight*vec3(.21,.19,.1)) * (.80+.20*ao);
	ALBEDO = OUTPUT_IS_SRGB ? pigment : pow(pigment,vec3(2.2));
	EMISSION = glow * base * vec3(.96,.80,.62);
	NORMAL_MAP = bump;
	NORMAL_MAP_DEPTH = .73;
	AO = orm.r;
	AO_LIGHT_AFFECT = .27;
	ROUGHNESS = orm.g;
	METALLIC = orm.b*.53;
	SPECULAR = .27;
}
