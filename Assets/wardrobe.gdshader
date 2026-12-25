shader_type spatial;
render_mode unshaded, cull_disabled;
uniform sampler2D wash : source_color, filter_linear_mipmap, repeat_enable;
uniform sampler2D expressions : source_color, filter_linear_mipmap, repeat_disable;
uniform int expression=-1;
uniform bool blue;
uniform bool close_up;
void vertex(){
	vec4 v=MODELVIEW_MATRIX*vec4(VERTEX,1.);
	vec4 clip=PROJECTION_MATRIX*v;
	if(close_up){
		clip.xy=v.xy*vec2(.75,sign(PROJECTION_MATRIX[1][1])*1.33333);
		clip.z=mix(clip.z,clip.w,.93);
	}
	POSITION=clip;
}
void fragment(){
	vec3 p=texture(wash,UV).rgb;
	if(expression>0){
		// 384 x 256 portrait crop. The margin keeps the neighbouring cells out of the mip chain.
		vec2 roi=(UV*vec2(1024.,512.)-vec2(320.,184.))/vec2(384.,256.);
		vec2 cell=vec2(float(expression%4),float(expression/4));
		vec2 border=min(roi,1.-roi)*vec2(384.,256.);
		vec2 dx=dFdx(roi)*.25,dy=dFdy(roi)*.25;
		float fade=smoothstep(8.,30.,min(border.x,border.y));
		fade*=1.-smoothstep(.085,.18,max(length(dx),length(dy))*4.);
		vec3 drawing=textureGrad(expressions,(cell+clamp(roi,0.,1.))*.25,dx,dy).rgb;
		p=mix(p,drawing,fade);
	}
	if(blue){
		float cloth=smoothstep(.04,.18,p.r-p.b);
		p=mix(p,vec3(.05*p.r+.11*p.g,.41*p.r+.45*p.g,.88*p.r+.16*p.b),cloth);
	}
	vec3 n=normalize((INV_VIEW_MATRIX*vec4(NORMAL,0.)).xyz);
	float key=dot(n,normalize(vec3(-.48,.78,.44)));
	float rim=1.-abs(dot(NORMAL,VIEW));
	vec3 shade=mix(vec3(.64,.62,.81),vec3(.95,.91,.94),smoothstep(-.28,-.12,key));
	shade+=vec3(.14,.11,.075)*smoothstep(.41,.57,key);
	if(expression>=0)shade=mix(vec3(1.),shade,.52);
	ALBEDO=p*shade+vec3(.07,.10,.135)*smoothstep(.68,.95,rim)*smoothstep(-.36,.74,n.y);
}
