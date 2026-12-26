shader_type spatial;
render_mode unshaded, cull_front, depth_draw_never, shadows_disabled;

uniform vec4 ink : source_color = vec4(0.055, 0.049, 0.108, 1.0);

void vertex() {
	vec4 view = MODELVIEW_MATRIX * vec4(VERTEX, 1.0);
	vec4 clip = PROJECTION_MATRIX * view;
	vec3 normal = normalize(MODELVIEW_NORMAL_MATRIX * NORMAL);
	// Extrude the far faces in screen space, including on skinned limbs.
	// Bound the stroke at scope zoom and taper it for distant silhouettes.
	vec2 direction = normal.xy + view.xy * normal.z / max(0.04, -view.z);
	direction.y *= sign(PROJECTION_MATRIX[1][1]);
	float pixels_per_metre = abs(PROJECTION_MATRIX[1][1]) * VIEWPORT_SIZE.y * 0.5 / max(0.04, clip.w);
	float width = clamp(0.021 * pixels_per_metre, 0.65, 2.4);
	clip.xy += direction / max(0.35, length(direction)) * (2.0 * width / VIEWPORT_SIZE) * clip.w;
	POSITION = clip;
}

void fragment() {
	ALBEDO = ink.rgb;
}
