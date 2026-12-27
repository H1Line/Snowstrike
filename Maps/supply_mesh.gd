extends "res://Assets/arsenal.gd"

const Kit=preload("res://Assets/kit.gd")
const INK="223048"
const WHITE="e3eaf1"
const RED="d83e32"
const AMBER="ed9834"
const ICE="76ecff"
const BRASS="f5bd65"

func cylinder(at,r,h,color,rotation=Vector3.ZERO,top=-1.):
	var m=CylinderMesh.new()
	m.radial_segments=12
	m.rings=0
	m.top_radius=r if top<0. else top
	m.bottom_radius=r
	m.height=h
	part(m,at,color,rotation)

func shell(at,size,color):
	var m=SphereMesh.new()
	m.radial_segments=12
	m.rings=6
	part(m,at,color,Vector3.ZERO,size)

func firework(trail):
	cylinder(Vector3.ZERO,.126,.87,RED)
	for h in [-.37,-.29,.31]:cylinder(Vector3.UP*h,.13,.046,BRASS)
	surface.set_color(Color(WHITE).srgb_to_linear())
	surface.set_uv2(Vector2(.06,.5))
	for j in 21:
		for corner in [0,1,2,2,1,3]:
			var step=j+corner%2
			var edge=corner>>1
			var radial=Vector3.BACK.rotated(Vector3.UP,step*TAU/12)
			surface.set_normal(radial)
			surface.set_uv(Vector2(step*.066,edge*.094))
			surface.add_vertex(radial*.128+Vector3.UP*(-.244+step*.023+edge*.094))
	cylinder(Vector3.UP*.427,.19,.075,INK)
	cylinder(Vector3.UP*.47,.193,.05,BRASS)
	cylinder(Vector3.UP*.659,.19,.34,RED,Vector3.ZERO,.018)
	cylinder(Vector3.UP*.797,.056,.091,BRASS,Vector3.ZERO,.008)
	cylinder(Vector3.DOWN*.49,.075,.17,STEEL)
	if trail:
		cylinder(Vector3.DOWN*.97,.028,.84,BRASS,Vector3.ZERO,.091)
		cylinder(Vector3.DOWN*1.63,.002,.52,AMBER,Vector3.ZERO,.03)

func base():
	cone(.19,.62,.56,.27,INK)
	cone(.36,.58,.67,.16,STEEL)
	cone(.455,.7,.7,.055,RIM)
	cone(.575,.66,.66,.2,RED)
	cone(.71,.7,.65,.085,INK)
	cone(.755,.65,.59,.056,WHITE)
	for j in 4:
		var a=j*PI/2
		var axis=Vector3.UP*a
		var out=Vector3.BACK.rotated(Vector3.UP,a)
		bar(out*.66+Vector3.UP*.214,Vector3(.3,.23,.53),STEEL,axis+Vector3.RIGHT*.5)
		bar(out*.807+Vector3.UP*.062,Vector3(.39,.122,.31),INK,axis)
		bar(out*.8+Vector3.UP*.18,Vector3(.32,.08,.23),AMBER,axis+Vector3.RIGHT*.5)
		for side in [-1,1]:
			var bolt=Vector3(side*.115,.566,.647).rotated(Vector3.UP,a)
			cylinder(bolt,.037,.036,BRASS,axis+Vector3.RIGHT*PI/2)
		var at=Vector3(.356,.89,.356).rotated(Vector3.UP,a)
		cylinder(at,.188,.35,STEEL)
		cylinder(at+Vector3.UP*.15,.202,.065,RIM)
		cylinder(at+Vector3.UP*.187,.17,.025,INK)
		var panel=Vector3(0,.565,.682).rotated(Vector3.UP,a+PI/4)
		bar(panel,Vector3(.37,.2,.08),INK,Vector3.UP*(a+PI/4))
		for k in range(-1,2):
			bar(Vector3(k*.091,.565,.731).rotated(Vector3.UP,a+PI/4),Vector3(.056,.097,.022),ICE,Vector3.UP*(a+PI/4))
	cone(.985,.203,.18,.43,STEEL)
	cone(1.198,.19,.19,.055,BRASS)

func aircraft():
	shell(Vector3.ZERO,Vector3(2.15,.84,1.58),STEEL)
	shell(Vector3.UP*.175,Vector3(2.03,.76,1.49),AMBER)
	shell(Vector3.UP*.34,Vector3(1.78,.53,1.27),WHITE)
	cone(.605,.185,.16,.095,INK)
	cone(.68,.122,.087,.085,RED)
	for side in [-1,1]:
		var lens=Vector3(0,-.04,side*.77)
		cylinder(lens,.27,.25,INK,Vector3.RIGHT*PI/2)
		cylinder(lens+Vector3.BACK*side*.133,.21,.045,RIM,Vector3.RIGHT*PI/2)
		cylinder(lens+Vector3.BACK*side*.16,.162,.055,INK,Vector3.RIGHT*PI/2)
		shell(lens+Vector3.BACK*side*.19,Vector3(.22,.22,.11),ICE)
		bar(Vector3(side*.66,-.83,0),Vector3(.12,.115,1.42),STEEL)
		for j in 5:bar(Vector3(side*.953,.077,j*.103-.206),Vector3(.12,.135,.052),INK,Vector3(.24,0,0))
	for j in 4:
		var a=j*PI/2
		var arm=Vector3.UP*(a+PI/4)+Vector3.RIGHT*(-.14)
		var at=Vector3(1.43,.34,1.43).rotated(Vector3.UP,a)
		bar(Vector3(.89,.165,.89).rotated(Vector3.UP,a),Vector3(.246,.184,1.55),INK,arm)
		bar(Vector3(.91,.268,.91).rotated(Vector3.UP,a),Vector3(.207,.106,1.28),WHITE,arm)
		bar(Vector3(1.08,.291,1.08).rotated(Vector3.UP,a),Vector3(.265,.221,.158),AMBER,arm)
		cylinder(at,.254,.32,STEEL)
		cylinder(at-Vector3.UP*.15,.212,.08,AMBER)
		cylinder(at+Vector3.UP*.15,.24,.084,RIM)
		cylinder(at+Vector3.UP*.23,.135,.16,INK)
		ring(at+Vector3.UP*.21,.949,.044,STEEL)
		ring(at+Vector3.UP*.26,.949,.022,AMBER)
		for k in 3:
			var angle=k*TAU/3+a
			bar(at+Vector3.BACK.rotated(Vector3.UP,angle)*.577+Vector3.UP*.103,Vector3(.058,.071,.746),STEEL,Vector3(-.175,angle,0))
		bar(Vector3(.555,-.534,.555).rotated(Vector3.UP,a),Vector3(.081,.755,.081),RIM,Vector3(.4,a+PI/4,0))

func parcel():
	bar(Vector3.UP*.486,Vector3(1.29,.95,1.29),"ae6134")
	for y in [.086,.888]:bar(Vector3.UP*y,Vector3(1.37,.158,1.37),STEEL)
	bar(Vector3.UP*.978,Vector3(1.29,.057,1.29),WHITE)
	for j in 4:
		var a=j*PI/2
		for k in 4:bar(Vector3(0,.236+k*.17,.65).rotated(Vector3.UP,a),Vector3(1.28,.157,.038),AMBER if k%2 else "cd762f",Vector3.UP*a)
		for side in [-1,1]:
			bar(Vector3(side*.43,.49,.673).rotated(Vector3.UP,a),Vector3(.103,.97,.061),RIM,Vector3.UP*a)
			bar(Vector3(side*.43,.948,.33).rotated(Vector3.UP,a),Vector3(.103,.127,.66),RIM,Vector3.UP*a)
		bar(Vector3(0,.49,.69).rotated(Vector3.UP,a),Vector3(.348,.348,.092),INK,Vector3.UP*a)
		bar(Vector3(0,.49,.743).rotated(Vector3.UP,a),Vector3(.162,.162,.023),ICE,Vector3(0,a,PI/4))

func make(parent,kind,at=Vector3.ZERO):
	var key="supply_"+kind
	if !meshes.has(key):
		surface.begin(Mesh.PRIMITIVE_TRIANGLES)
		match kind:
			"drone":aircraft()
			"crate":parcel()
			"launcher":base()
			"rocket","trail":firework(kind=="trail")
			"rotor":
				for i in 3:
					var a=i*TAU/3
					bar(Vector3(0,0,.49).rotated(Vector3.UP,a),Vector3(.161,.035,.747),INK,Vector3(0,a,.15))
					bar(Vector3(0,0,.802).rotated(Vector3.UP,a),Vector3(.165,.042,.098),BRASS,Vector3(0,a,.15))
				cone(.029,.143,.09,.093,WHITE)
		surface.index()
		surface.generate_tangents()
		meshes[key]=surface.commit()
		surface.clear()
	var node=MeshInstance3D.new()
	node.mesh=meshes[key]
	node.material_override=Kit.material(-2)
	node.position=at
	parent.add_child(node)
	return node
