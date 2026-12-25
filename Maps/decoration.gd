extends RefCounted
const Kit=preload("res://Assets/kit.gd")

static func plank(a,pos,size,tile):
	var b=Kit.block(a,size,tile)
	b.position=pos
	return b

static func light(a,x,y,z,energy,radius):
	var lamp=OmniLight3D.new()
	a.add_child(lamp)
	lamp.position=Vector3(x,y,z)
	lamp.light_color=Color("ffbb78")
	lamp.light_energy=energy
	lamp.omni_range=radius
	lamp.omni_attenuation=1.36
	a.lamps.append(lamp)

static func street(a,s):
	# Vary the setbacks and heights at the corners. The playable footprint
	# stays mirrored, even where façades and trees differ.
	for j in 6:
		var x=-30+12*j
		var z=s*(28 if j in [1,2,3] else 31)
		var home=a.prop("flats"+str((j+int(s>0))%2),x,z)
		home.scale.y=[1.43,1.22,1.22,1.22,1.08,1.08][j]
		if j in [1,3,4]:
			var front=z-s*2.85
			plank(a,Vector3(x,1.96,front),Vector3(1.86,3.8,.88),43)
			plank(a,Vector3(x,3.91,front),Vector3(2.84,.22,1.98),4)
			plank(a,Vector3(x,3.55,front-s*.51),Vector3(.88,.19,.21),28)
	for i in 4:
		var home=a.prop("flats"+str(i%2),s*42,-18+12*i,Vector3.ZERO,PI/2)
		home.scale.y=1.15 if i<2 else 1.52
	for i in 7:
		var x=-32+i*10.4+sin(i+4*s)*1.5
		var tree="birch"+str(i%2) if i%3!=0 else "pine"
		a.prop(tree,x,24.3*s,Vector3.ZERO,i,.39,1.15+.34*sin(i*8+s))
	for k in range(5):a.prop("birch"+str(k%2),37.3*s,-19+9*k,Vector3.ZERO,1.27*k,.29,1.1+.36*cos(k*8))
	for k in [0,1]:
		var z=12+k*4
		for i in 6:
			plank(a,Vector3(s*21,.23+.452*i,z),Vector3(8.02,.405,.534),14 if i%2 else 42)
		for j in [-1,0,1]:plank(a,Vector3(s*21+3.89*j,1.42,z),Vector3(.19,2.85,.61),55)
		plank(a,Vector3(s*21,2.85,z),Vector3(8.08,.128,.624),4)
	# Out-of-play raised planting beds contain the snow banks at the perimeter.
	for i in range(-34,36,4):
		plank(a,Vector3(i,2.36,s*23.82),Vector3(4,.13,1.73),4)
		if i%8==-2:plank(a,Vector3(i,1.13,s*23),Vector3(.15,2.38,.13),45)
	for j in [-1,1]:
		light(a,s*13.4,4.7,j*5.25,1.82,8.9)
		light(a,s*31,4.78,j*9,1.64,9.3)
	if s==1:a.prop("snowman",1.35,15.2,Vector3.ZERO,-.6,2.14,.65)
	# Scraped snow at the sides of each berm.
	for pair in [[16,-9],[15,9]]:
		var x=s*pair[0]
		var z=pair[1]
		plank(a,Vector3(x,1.21,z),Vector3(5.03,.12,1.35),4)
		for k in [-1,1]:plank(a,Vector3(x+k*1.08,.793,z),Vector3(.045,.76,1.34),44)
	a.prop("sign"+str(int(s>0)),s*35.89,0,Vector3.ZERO,s*PI/2,1.05,1.4)

static func rink(a):
	light(a,0,2.02,-14.1,1.16,6.1)
	# Festoon cable above the ice sags between the four corner lamps.
	for j in [-1,1]:
		for i in range(24):
			var x=(i-11.5)*1.12
			var y=4.36+.0043*x*x
			var line=plank(a,Vector3(x,y,j*5.25),Vector3(1.15,.034,.034),1)
			line.rotation.z=atan(.0086*x)
			if i%2==0:
				plank(a,Vector3(x,y-.105,j*5.25),Vector3(.046,.18,.046),0)
				plank(a,Vector3(x,y-.24,j*5.25),Vector3(.126,.184,.126),28 if i%6 else 29)