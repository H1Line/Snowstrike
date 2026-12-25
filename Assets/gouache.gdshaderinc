// The same dry brush plate in local coordinates for props, world space for architecture.
// The three channels have different stroke sizes and directions.
uniform sampler2D gouache : filter_linear_mipmap, repeat_enable;
vec3 brush_at(vec3 p){
	vec2 uv=vec2(p.x-.62*p.z,p.y+.54*p.z+.23*p.x);
	vec3 plate=texture(gouache,uv).rgb-.5;
	float edge=texture(gouache,uv.yx*2.71).g-.5;
	return vec3(plate.r*.52+plate.g*.12+plate.b*.03,plate.g,edge);
}
vec3 lay_paint(vec3 base,vec3 brush,float light,float strength){
	float value=dot(base,vec3(.27,.59,.14));
	vec3 pigment=mix(vec3(value),base,1.06);
	float plane=smoothstep(-.025,.16,light+brush.x*.13);
	vec3 shadow=vec3(.76,.78,.95)*pigment+vec3(.016,.01,.042);
	vec3 sun=vec3(1.045,1.01,.966)*pigment+vec3(.017,.01,.006);
	vec3 wash=mix(shadow,sun,plane);
	wash+=brush.x*(pigment*.245+vec3(.083,.065,.044));
	wash+=brush.y*vec3(.025,.017,-.01)+.015*smoothstep(.214,.285,brush.z)*smoothstep(.07,.55,light);
	return clamp(mix(base,wash,strength),vec3(.012,.012,.026),vec3(1.));
}
