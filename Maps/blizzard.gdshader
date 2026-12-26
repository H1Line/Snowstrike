shader_type spatial;
render_mode unshaded, cull_disabled, depth_draw_never, fog_disabled;

varying vec3 world;
void vertex() {
	world = (MODEL_MATRIX * vec4(VERTEX, 1.)).xyz;
}
void fragment() {
	float x = world.x + world.z;
	float y = world.y;
	float gust = sin(x*.31 + y*.63 - TIME*2.) + sin(x*.61 - y*.45 - TIME*3.1);
	vec2 p = vec2(x*.59 - TIME*6., y*2.7 + x*.32 + TIME*3.);
	float seed = fract(sin(dot(floor(p),vec2(23.61,74.19)))*4287.);
	float flakes = step(.87,seed)*(1.-smoothstep(.06,.3,length(fract(p)-.5)));
	ALBEDO = mix(vec3(.48,.69,.91),vec3(.98,1.,1.),.49 + gust*.13 + flakes*.24);
	ALPHA = (.57 + .09*gust + flakes*.18)*(1.-smoothstep(24.,55.,y+gust*3.));
}
