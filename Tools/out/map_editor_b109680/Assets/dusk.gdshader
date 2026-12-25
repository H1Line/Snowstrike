shader_type sky;
uniform bool retro=false;
void sky(){
	vec3 d=EYEDIR;
	float h=max(0.,d.y);
	vec3 sky=mix(vec3(.814,.594,.575),vec3(.267,.338,.527),smoothstep(.0,.32,h));
	sky=mix(sky,vec3(.025,.055,.18),smoothstep(.22,.85,h));
	vec2 p=d.xz/max(h+.15,.01);
	float wave=sin(p.x*3.+sin(p.y*4.))*.045;
	float glow=exp(-abs(h-.48+wave)*19.);
	sky+=glow*vec3(.025,.039,.081);
	float m=distance(d,normalize(vec3(.65,.39,-.75)));
	sky+=vec3(.97,.78,.44)*(1.-smoothstep(.043,.045,m))+.095*exp(-m*6.);
	vec2 s=floor(p*95.);
	if(h>.24 && fract(sin(dot(s,vec2(63.12,35.14)))*4381.5)>.998){sky+=.46;}
	COLOR=retro?floor(sky*64.)/64.:sky;
}