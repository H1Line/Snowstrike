// Four columns of two rows with a 16 px wrapped gutter on 512 px tiles.
// UVs in metres are continuous across coplanar faces. Take derivatives before wrapping.
uniform sampler2D surface_color : source_color, filter_linear_mipmap, repeat_disable;
uniform sampler2D surface_normal : filter_linear_mipmap, repeat_disable;
uniform sampler2D surface_orm : filter_linear_mipmap, repeat_disable;

vec3 finish_surface(vec3 base, vec2 metres, vec2 finish, out vec3 bump, out vec3 orm) {
	float tile_id = clamp(floor(finish.x*8.),0.,7.);
	vec2 grid = vec2(4.,2.);
	vec2 origin = vec2(mod(tile_id,4.),floor(tile_id/4.));
	vec2 texel = (origin+.03125+fract(metres)*.9375)/grid;
	vec2 dx = dFdx(metres), dy = dFdy(metres);
	float span = 480.*max(length(dx),length(dy));
	float detail = 1.-smoothstep(8.,32.,span);
	vec2 footprint = (.9375/grid)*min(1.,12./max(span,.001));
	dx *= footprint;
	dy *= footprint;
	vec3 stain = textureGrad(surface_color,texel,dx,dy).rgb;
	vec3 pigment = OUTPUT_IS_SRGB ? stain : pow(stain,vec3(.45455));
	orm = textureGrad(surface_orm,texel,dx,dy).rgb;
	bump = mix(vec3(.5,.5,1.),textureGrad(surface_normal,texel,dx,dy).rgb,detail);
	float rim = smoothstep(.7,1.,finish.y);
	float shelter = smoothstep(.17,.5,finish.y);
	vec3 wash = mix(vec3(1.),pigment/.91,detail);
	return base * wash * mix(vec3(.87,.89,.97),vec3(1.),shelter)
		* mix(1.,orm.x,.34) + rim * (.022+.025*orm.b)*wash;
}
