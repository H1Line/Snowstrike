extends Node3D
var drifts=[]
var drift_models=[]
var bases=[Vector3(-24,0,0),Vector3(24,0,0)]
var extents=Vector2i(29,20)
var index=0
const Kit=preload("res://Assets/kit.gd")
const titles=["Courtyard","Frost Station","Snow Fortress","Тренировочный парк","Крепость · прототип"]
var level
var drift_sectors=[]
var front
var visual=true
var gray=false
var grid=AStarGrid2D.new()
var blockers=[]
var sky
var flakes
var lamps=[]

func proxy(parent,size,tint):
	var mesh=MeshInstance3D.new()
	mesh.mesh=BoxMesh.new()
	mesh.mesh.size=size
	var mat=StandardMaterial3D.new()
	mat.albedo_color=tint
	mesh.material_override=mat
	parent.add_child(mesh)
	return mesh

func prop(id,x,z,sz=Vector3.ZERO,angle=0.0,y=0.0,scale_factor=1.0):
	if sz.length()>0:
		var b=box(Vector3(x,y+sz.y/2,z),sz)
		b.rotation.y=angle
		if id=="cover":b.add_to_group("soft")
		if y<1.6 and sz.y>.45:
			var size=Vector2(sz.x,sz.z)
			if absf(sin(angle))>0.6:size=Vector2(sz.z,sz.x)
			blockers.append(Rect2(Vector2(x,z)-size/2,size).grow(.48))
	if visual and gray:
		if sz.length()>0:proxy(self,sz,Color(.62,.62,.62)).transform=Transform3D(Basis(Vector3.UP,angle),Vector3(x,y+sz.y*.5,z))
		return null
	if visual:return Kit.model(id,self,Vector3(x,y,z),angle,scale_factor)
	return null

func block(at,sz,tile=40,rot=Vector3.ZERO,icy=false):
	var b=box(at,sz)
	b.rotation=rot
	if icy:b.add_to_group("ice")
	if visual:
		if gray:proxy(b,sz,Color(.28,.35,.42) if icy else Color(.69,.69,.69))
		else:Kit.block(b,sz,tile)
	register_bounds(at,sz,rot)
	return b

func register_bounds(at,sz,rot):
	if at.y-sz.y/2<1.65 and at.y+sz.y/2>.42 and rot==Vector3.ZERO:
		blockers.append(Rect2(Vector2(at.x-sz.x/2,at.z-sz.z/2),Vector2(sz.x,sz.z)).grow(.5))

func ramp(x,z,w,h,d,sign_dir,ice=false):
	var angle=atan2(h,d)*sign_dir
	block(Vector3(x,h*.5-.115,z),Vector3(w,.23,sqrt(h*h+d*d)),34 if ice else 4,Vector3(angle,0,0),ice)
	if visual and !gray:
		for j in [-1,1]:
			var rail=Kit.block(self,Vector3(.1,.06,sqrt(h*h+d*d)),11)
			rail.rotation.x=angle
			rail.position=Vector3(x+j*(w/2-.06),h*.5+.013,z)

func scenery():
	var world=WorldEnvironment.new()
	var env=Environment.new()
	world.environment=env
	add_child(world)
	env.background_mode=Environment.BG_SKY
	env.sky=Sky.new()
	sky=ShaderMaterial.new()
	sky.shader=preload("res://Assets/dusk.gdshader")
	sky.set_shader_parameter("retro",Kit.retro)
	env.sky.sky_material=sky
	env.ambient_light_source=Environment.AMBIENT_SOURCE_COLOR
	env.ambient_light_color=Color("aebee3")
	env.ambient_light_energy=.38
	env.fog_enabled=true
	env.fog_density=.008
	env.fog_light_color=Color("8796b7")
	env.fog_sky_affect=.07
	var sun=DirectionalLight3D.new()
	sun.rotation_degrees=Vector3(-39,-28,0)
	sun.light_color=Color("ffdfc3")
	sun.light_energy=.35
	sun.shadow_enabled=true
	sun.directional_shadow_max_distance=68
	add_child(sun)
	flakes=CPUParticles3D.new()
	flakes.amount=2300 if index==0 else 1450
	flakes.lifetime=7
	flakes.preprocess=6
	flakes.emission_shape=CPUParticles3D.EMISSION_SHAPE_BOX
	flakes.emission_box_extents=Vector3(extents.x+3,3,extents.y+3)
	flakes.position.y=10
	flakes.gravity=Vector3(.18,-.58,.025)
	flakes.direction=Vector3(.6,-1,.1)
	flakes.initial_velocity_min=.45
	flakes.initial_velocity_max=1.05
	flakes.mesh=QuadMesh.new()
	flakes.mesh.size=Vector2(.046,.046)
	var mat=StandardMaterial3D.new()
	mat.shading_mode=BaseMaterial3D.SHADING_MODE_UNSHADED
	mat.billboard_mode=BaseMaterial3D.BILLBOARD_ENABLED
	flakes.mesh.material=mat
	add_child(flakes)

func build(i,custom=null):
	index=i
	visual=DisplayServer.get_name()!="headless"
	if i==4:
		level=custom.instantiate() if custom else preload("res://Level/map.gd").new()
		if !level or level.get_script()!=preload("res://Level/map.gd"):
			if level:level.free()
			level=preload("res://Level/map.gd").new()
			add_child(level)
			level.errors=["Нужна карта на основе MapTemplate"]
			return
		add_child(level)
		if custom:
			if !level.validate().is_empty():return
			for pile_node in level.piles:
				drifts.append(pile_node.global_position)
				drift_sectors.append(pile_node.section)
			return
		gray=true
		front=preload("res://Maps/front.gd").new()
		extents=front.extents
		front.build(self)
		build_grid(extents.x,extents.y)
		front.opened=-1
		front.unlock(0)
		preload("res://Level/legacy.gd").attach(self,level)
		level.validate()
		return
	if index==0:
		extents=Vector2i(36,23)
		gray=OS.get_cmdline_user_args().has("--graybox")
		bases=[Vector3(-31,0,0),Vector3(31,0,0)]
	if visual and !gray:scenery()
	if visual and gray:
		var sun=DirectionalLight3D.new()
		sun.rotation_degrees=Vector3(-47,30,0)
		sun.shadow_enabled=true
		add_child(sun)
	var w=extents.x
	var d=extents.y
	block(Vector3(0,-1,0),Vector3(w*2+8,2,d*2+7),64 if i==0 else 40)
	for side in [-1,1]:
		block(Vector3(0,1.14,side*(d+.8)),Vector3(w*2+2,2.4,1.6),45 if i==1 else 18)
		block(Vector3(side*(w+.8),1.14,0),Vector3(1.6,2.4,d*2+2),18)
		box(Vector3(0,8,side*(d+1)),Vector3(w*2+6,20,1))
		box(Vector3(side*(w+1),8,0),Vector3(1,20,d*2+4))
		if i==0:
			if visual and !gray:preload("res://Maps/decoration.gd").street(self,side)
			courtyard(side)
			continue
		for x in range(-w,w,4):
			prop("pine",x,side*(d+1.6),Vector3.ZERO,0,0,.95+absf(sin(x))*1.36)
		for z in range(-d,d,5):
			prop("pine",side*(w+1.6),z,Vector3.ZERO,0,0,1.3+absf(cos(z))*.76)
		if i==3:
			training(side)
			continue
		for z in [-9,9]:
			prop("pine",side*25,z,Vector3(.7,4,.7),0,0,1.19)
			prop("lamp",side*17,z,Vector3(.36,4.9,.36))
			if visual:
				var light=OmniLight3D.new()
				add_child(light)
				light.position=Vector3(side*17,4.75,z)
				light.light_color=Color("ffb563")
				light.light_energy=1.65
				light.omni_range=8.4
				lamps.append(light)
		var t=0 if side==-1 else 1
		prop("sign"+str(t),side*(w-2),0,Vector3(1.1,1.65,.18),PI/2)
		prop("snowman",side*26,side*6,Vector3(.79,1.61,.79),-side*PI/2)
		for k in [-1,1]:
			prop("crate",side*19,k*2.7,Vector3(1.21,1.26,1.21))
			prop("cover",side*13,k*8,Vector3(3.8,1.59,1.18),PI/2)
		if i==1:station(side)
		if i==2:fortress(side)

	make_drifts()
	if i==0:
		block(Vector3(0,.01,0),Vector3(24,.05,10),34,Vector3.ZERO,true)
		prop("arch",0,-16)
		# Navigable tunnel keeps the clear space below its roof.
		for j in [-1,1]:
			box(Vector3(j*2.7,1.31,-16),Vector3(.51,2.62,5.2))
			register_bounds(Vector3(j*2.7,1.31,-16),Vector3(.51,2.62,5.2),Vector3.ZERO)
		box(Vector3(0,2.77,-16),Vector3(6,.38,5.4))
		if gray and visual:
			for j in [-1,1]:proxy(self,Vector3(.51,2.62,5.2),Color.GRAY).position=Vector3(j*2.7,1.31,-16)
			proxy(self,Vector3(6,.38,5.4),Color.GRAY).position=Vector3(0,2.77,-16)
		prop("slidebase",0,14,Vector3(4,2.14,4))
		if visual and !gray:preload("res://Maps/decoration.gd").rink(self)
	else:block(Vector3(0,.012,0),Vector3(14,.05,7),34,Vector3.ZERO,true)
	build_grid(w,d)

func build_grid(w,d):
	grid.region=Rect2i(1-w,1-d,2*w-1,2*d-1)
	grid.cell_size=Vector2.ONE
	grid.diagonal_mode=AStarGrid2D.DIAGONAL_MODE_ONLY_IF_NO_OBSTACLES
	grid.update()
	for rect in blockers:
		for x in range(floori(rect.position.x),ceili(rect.end.x)+1):
			for z in range(floori(rect.position.y),ceili(rect.end.y)+1):
				if grid.is_in_bounds(x,z) and rect.has_point(Vector2(x,z)):grid.set_point_solid(Vector2i(x,z))

func side_ramp(x,z,h,length,s,icy):
	var angle=atan2(h,length)*s
	var span=sqrt(length*length+h*h)
	block(Vector3(x,h*.5-.125,z),Vector3(span,.25,3.8),34 if icy else 4,Vector3(0,0,angle),icy)
	if visual and !gray:
		for j in [-1,1]:
			var rail=Kit.block(self,Vector3(span,.04,.12),14)
			rail.rotation.z=angle
			rail.position=Vector3(x,h*.5+.02,z+j*1.79)

func courtyard(s):
	# A continuous run-up to the garage roofs, then two gaps into the centre.
	side_ramp(s*25,-16,2.8,10,-s,false)
	for x in [17,9]:prop("garage"+str(int(s>0)),s*x,-16,Vector3(6,2.8,5.5))
	# Vans interrupt sight lines between the two bases.
	prop("pine",s*33.5,12,Vector3(.69,4,.69),0,0,1.26)
	prop("birch0",s*28.5,-11,Vector3(.38,4,.38))
	prop("swings",s*12,18.47,Vector3.ZERO)
	for k in [-1,1]:prop_collision(Vector3(s*12+k*2,1.63,18.47),Vector3(.2,3.26,2.18))
	prop("van"+str(int(s>0)),s*23,0,Vector3(2.4,2.44,6.6),PI if s>0 else 0.)
	for j in [-1,1]:
		prop("lamp",s*13.4,j*5.25,Vector3(.32,4.9,.32))
		prop("lamp",s*31,j*9,Vector3(.32,4.9,.32))
		prop("board1",s*11.88,j*3.48,Vector3(3.04,1.1,.24),PI/2)
		prop("board0",s*7.9,j*5,Vector3(8,1.1,.24))
	# The sides of the rink double as jump-off points.
	block(Vector3(s*16,.61,-9),Vector3(5,1.22,1.32),40).add_to_group("soft")
	prop("cover",s*5,-9.6,Vector3(3.8,1.59,1.18))
	# The playground's snow slide feeds both approaches to the lower lane.
	side_ramp(s*6,14,2.14,8,-s,true)
	block(Vector3(s*15,.61,9),Vector3(5,1.22,1.32),40).add_to_group("soft")
	prop("bench",s*5,9,Vector3(2.12,1.06,.59),PI)
	for z in [12,16]:
		block(Vector3(s*21,1.42,z),Vector3(8,2.84,.5),14)
	block(Vector3(s*21,.01,14),Vector3(9,.06,3.55),34,Vector3.ZERO,true)

func station(s):
	for k in [-1,1]:
		for x in [9,16]:prop("lab",s*x,k*14,Vector3(6,3.8,5.1))
		block(Vector3(s*12,3.28,k*9.25),Vector3(15,.42,5),23)
		block(Vector3(s*7,1.52,k*7),Vector3(5,3.1,.35),38)
		ramp(s*5,k*12,2.8,3.49,9,k,true)
	for k in [-1,1]:
		for j in [5,11,18]:
			block(Vector3(s*j,1.55,k*10.88),Vector3(.37,3.1,.37),37)
		block(Vector3(s*12,3.37,k*6.66),Vector3(15,.3,.22),29)
		block(Vector3(s*12,3.9,k*11.54),Vector3(15,1.1,.24),26)
	prop("lab",s*9,0,Vector3(6,3.8,5.1))
	for j in 3:prop("crate",s*(j*2+1),s*15,Vector3(1.21,1.26,1.21))

func fortress(s):
	for k in [-1,1]:
		for i in 4:
			block(Vector3(s*15,4.78,k*(2.76+i*2.35)),Vector3(3,.66,1.24),4)
		block(Vector3(s*15,2.4,k*8),Vector3(3.08,.48,6.99),38 if s>0 else 37)
		prop("tower",s*17,k*14,Vector3(4.98,5.4,4.98))
		block(Vector3(s*15,2.23,k*8),Vector3(3,4.46,7),44)
		block(Vector3(s*15,2.23,k*2.9),Vector3(3,4.46,2.2),44)
		ramp(s*12,k*12,3.1,4.46,11,-k,true)
		block(Vector3(s*13.8,4.31,k*17),Vector3(5,.3,1.72))
		prop("cover",s*5,k*9,Vector3(3.8,1.59,1.18))
	block(Vector3(s*15,3.16,0),Vector3(3.22,.37,4),9 if s>0 else 6)
	block(Vector3(s*15,3.6,0),Vector3(3,1.72,10),4)
	prop("tower",s*3.5,s*14,Vector3(4.98,5.4,4.98))

func training(s):
	# A clear central lane for moving targets. North is a step/gap circuit,
	# south links ice acceleration to a slide gate and a pair of rebound walls.
	for j in 6:
		block(Vector3(s*(20-j*1.35),.17*(j+1),-13),Vector3(1.35,.34*(j+1),4),4)
	block(Vector3(s*10,1.88,-13),Vector3(5.2,.32,4),38)
	block(Vector3(s*3,1.88,-13),Vector3(4,.32,4),40)
	side_ramp(s*20,13,2.1,8,s,true)
	block(Vector3(s*25,1.05,13),Vector3(2,2.1,4),4)
	block(Vector3(s*10,.01,13),Vector3(12,.045,4),34,Vector3.ZERO,true)
	block(Vector3(s*10,1.53,13),Vector3(.51,.42,4),37)
	for z in [10.82,15.18]:
		block(Vector3(s*10,1.54,z),Vector3(.61,3.08,.38),23)
	for z in [11,15]:
		block(Vector3(s*2,1.91,z),Vector3(4,3.82,.38),38)
	if visual:
		for x in [4,8,12,16,20,24]:
			for z in [-5,5]:Kit.block(self,Vector3(.1,.013,1.1),45).position=Vector3(s*x,.011,z)

func prop_collision(at,size):
	box(at,size)
	register_bounds(at,size,Vector3.ZERO)

func box(at,size):
	var body=StaticBody3D.new()
	var shape=CollisionShape3D.new()
	shape.shape=BoxShape3D.new()
	shape.shape.size=size
	body.add_child(shape)
	body.position=at
	add_child(body)
	return body
func start(team,num):
	return Vector3((30 if index==0 else 23)*(1 if team else -1),.12,[-5.0,5.0,0.0,7.0,-7.0][num%5])

func pile(x,z,y=0.0):
	var at=Vector3(x,y,z)
	drifts.append(at)
	if visual:
		drift_models.append(Kit.model("drift",self,at,drifts.size()*2.39))

func make_drifts():
	for s in [-1,1]:
		if index==0:
			pile(s*33,3)
			pile(s*21,9)
			pile(s*27,-8)
			pile(s*11,12)
			pile(s*16,-4)
			pile(s*17,-16,2.8)
			pile(s*2,-16)
			pile(s*7,2.5)
		elif index==3:
			for k in 6:pile(s*(3+3*k),-7)
		else:
			pile(s*24,s*3)
			pile(s*18,-s*6)
			pile(s*21,s*9)
			pile(s*2,-s*5)
			pile(s*12,s*4)
			pile(s*3,s*11)


func available_pile(i):
	if !level:return true
	if drift_sectors[i] not in level.allowed:return false
	return front!=null or level.piles[i].enabled

func closest_drift(pos):
	var best=INF
	var target=pos
	for i in drifts.size():
		if !available_pile(i):continue
		var d=drifts[i]
		var dist=d.distance_squared_to(pos)
		if absf(d.y-pos.y)<1.9 and dist<best:
			target=d
			best=dist
	return target

func drift_at(pos):
	var best=INF
	var closest=-1
	for i in drifts.size():
		if !available_pile(i):continue
		var d=drifts[i]
		var dist=d.distance_squared_to(pos)
		var reach=level.piles[i].settings.reach if level and !front else 2.25
		if dist>=best or dist>=reach*reach:continue
		var q=PhysicsRayQueryParameters3D.create(pos+Vector3.UP*.9,d+Vector3.UP*.65,1)
		if get_world_3d().direct_space_state.intersect_ray(q).is_empty():
			closest=i
			best=dist
	return closest
