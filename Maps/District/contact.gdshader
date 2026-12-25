shader_type spatial;
render_mode unshaded, blend_mix, depth_draw_never, cull_disabled;
void fragment() {
	vec2 p=abs(UV*2.-1.);
	float falloff=1.-smoothstep(.42,1.,length(p));
	ALBEDO=vec3(.12,.15,.29);
	ALPHA=.34*falloff;
}
