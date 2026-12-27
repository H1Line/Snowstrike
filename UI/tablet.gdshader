shader_type canvas_item;
render_mode unshaded;
uniform sampler2D screen : hint_screen_texture, repeat_disable, filter_linear;
void fragment() {
	vec3 base = texture(screen, SCREEN_UV).rgb;
	float luma = dot(base,vec3(.27,.64,.09));
	vec3 phosphor = vec3(.84,1.,.927)*luma;
	vec3 color = mix(base,phosphor,.65);
	float scan = sin(FRAGCOORD.y*2.0944 + TIME*1.7)*.036;
	float pulse = .026*sin(TIME*9.3)+.014*sin(TIME*16.8+UV.y*3.);
	float flutter = smoothstep(.7,1.,sin(TIME*2.8))*sin(TIME*37.)*.023;
	float edge = dot(UV-.5,UV-.5);
	float sheen = smoothstep(.16,.18,UV.x+.43*UV.y)-smoothstep(.18,.65,UV.x+.43*UV.y);
	float sweep = max(0.,1.-abs(UV.y-fract(TIME*.15)*1.3+.15)*14.);
	COLOR = vec4(color*(1.07+pulse+flutter+scan-.23*edge)+vec3(.65,1.,.88)*(.017*sheen+.038*sweep),1.);
}
