shader_type spatial;
render_mode unshaded, cull_front;
void vertex(){
	vec2 a=(UV2-.5)*vec2(TAU,PI);
	vec3 radial=vec3(cos(a.x)*cos(a.y),sin(a.y),sin(a.x)*cos(a.y));
	float tile=floor(UV.x*8.)+8.*floor(UV.y*8.);
	float width=(tile==50. || tile==59.) ? .001 : .0065;
	VERTEX+=radial*width;
}
void fragment(){
	ALBEDO=vec3(.10,.072,.15);
}