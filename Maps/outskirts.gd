extends "res://Level/map.gd"

const HALF=210
var side=0
const STOPS=[210.,162.,99.,49.,20.]
const STARTS=[100.,210.,300.,375.]
const TRAVEL=30.
var squall
var phase=0
const DAMAGE=[0,4,8,13,20]
var radius=-1.
var countdown=0
var moving=false

func shrink(seconds):
	phase=0
	var next=STOPS[0]
	countdown=0
	moving=false
	for i in STARTS.size():
		var elapsed=seconds-STARTS[i]
		if elapsed<0:
			countdown=ceili(-elapsed)
			break
		phase=i+1
		next=lerpf(STOPS[i],STOPS[i+1],minf(1.,elapsed/TRAVEL))
		if elapsed<TRAVEL:
			countdown=ceili(TRAVEL-elapsed)
			moving=true
			break
	if next==radius:return
	radius=next
	if squall:
		squall.visible=phase>0
		squall.scale=Vector3(radius,1,radius)

func build_storm():
	squall=Node3D.new()
	add_child(squall)
	var mat=ShaderMaterial.new()
	mat.shader=preload("res://Maps/blizzard.gdshader")
	for extra in [0.,.04,.1]:
		var veil=MeshInstance3D.new()
		veil.mesh=BoxMesh.new()
		veil.mesh.size=Vector3(2.+extra,70,2.+extra)
		veil.position.y=30
		veil.material_override=mat
		veil.cast_shadow=GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
		squall.add_child(veil)

func weather(at,flakes):
	var inside=outside_front(at)
	var env=$Environment/Twilight.environment
	env.fog_density=.21 if inside else .0036
	env.fog_light_color=Color(.81,.9,1.) if inside else Color(.53,.59,.78)
	env.fog_sky_affect=1. if inside else .04
	flakes.gravity=Vector3(17,-4,4) if inside else Vector3(.18,-.58,.025)

func outside_front(pos):
	return phase>0 and maxf(absf(pos.x),absf(pos.z))>radius

func surface(at):
	var ray=PhysicsRayQueryParameters3D.create(Vector3(at.x,60,at.z),Vector3(at.x,-1,at.z),1)
	var hit=get_world_3d().direct_space_state.intersect_ray(ray)
	return hit.get("position",at)+Vector3.UP*.12

func restrict(p,_prior):
	p.position=p.position.clamp(Vector3(-209.6,-10,-209.6),Vector3(209.6,100,209.6))

func within(pos):
	return maxf(absf(pos.x),absf(pos.z))<=HALF

func deploy(p,rank):
	var angle=side*PI/2+p.team*PI
	var lane=(rank+3*p.deaths)%10
	var at=Vector3((lane-4.5)*5,.12,191+lane%2*4)
	if phase>0:
		at.x*=minf(1.,radius/32.)
		at.z=radius-minf(22.,radius*.4)-lane%2*3
		at=surface(at.rotated(Vector3.UP,angle))
	else:at=at.rotated(Vector3.UP,angle)
	p.spawn(at,angle)

func prop(parent,id,at,angle=0.):
	var node=load("res://Maps/District/"+id+".tscn").instantiate()
	node.position=at
	node.rotation.y=angle
	if id in ["Flats","Boiler","School","Tower"]:
		node.get_node("Visual").visibility_range_end=350
	parent.add_child(node)
	return node

func pad(parent,at,target):
	var jump=preload("res://Level/pad.gd").new()
	jump.position=at+Vector3.UP*.04
	jump.section=0
	jump.radius=1.38
	jump.landing=Marker3D.new()
	jump.landing.position=target-jump.position
	jump.add_child(jump.landing)
	parent.add_child(jump)
	prop(jump,"Boost",Vector3.ZERO,Vector3.FORWARD.signed_angle_to((target-at)*Vector3(1,0,1),Vector3.UP))
	pads.append(jump)

func zip(parent,a,b,speed):
	var line=preload("res://Level/zip.gd").new()
	line.section=0
	line.speed=speed
	line.height=3.25
	line.radius=2.46
	line.grounded_only=false
	parent.add_child(line)
	line.start=prop(line,"Anchor",a)
	line.end=prop(line,"Anchor",b)
	var wire=prop(line,"Cable",a+Vector3.UP*4.45)
	wire.name="Wire"
	wire.basis=Basis.looking_at(a-b).scaled_local(Vector3(1,1,a.distance_to(b)))
	lines.append(line)

func hill(parent,x,z,r,h):
	var mesh=MeshInstance3D.new()
	var slope=CylinderMesh.new()
	slope.radial_segments=12
	slope.top_radius=r*.28
	slope.bottom_radius=r
	slope.height=h+.1
	mesh.mesh=slope
	mesh.material_override=$Geometry/Ground/Floor.mesh.material
	mesh.position=Vector3(x,h*.5-.05,z)
	parent.add_child(mesh)
	mesh.create_trimesh_collision()

func _ready():
	allowed=[0]
	signature="outskirts-1"
	for i in 4:
		var town=Node3D.new()
		town.rotation.y=i*PI/2
		$Geometry.add_child(town)
		# Sheltered spawn, two fast exits and a walkable garage bank.
		for sign_x in [-1,1]:
			var x=sign_x*[17,22,14,19][i]
			if i==1:
				prop(town,"Annex",Vector3(x,0,172),PI)
			else:
				for j in range(-1,1 if i==2 else 2):prop(town,"Garage"+str(j+i+1),Vector3(x+6*j,0,172),PI)
			if i!=1:prop(town,"Steps340" if i==3 else "PloughBank",Vector3(x,0,179.47))
			var roof=3.81 if i==1 else 3.41
			prop(town,"Van",Vector3(x*2,0,151),PI/2)
			prop(town,"Lamp",Vector3(x+10,0,168))
			pad(town,Vector3(x*.41,0,185),Vector3(x,roof,172))
			zip(town,Vector3(x,roof,170),Vector3(sign_x*[11,12,11,10][i],[7.16,7.16,17.21,7.22][i],125),26.)
		prop(town,"Cover3",Vector3(0,0,179))
		var high=[7.16,7.16,17.21,7.22][i]
		match i:
			0:
				prop(town,"School",Vector3(0,0,124))
				prop(town,"FireEscape",Vector3(-8.9,0,130.18),-PI/2)
				prop(town,"Court",Vector3(-39,0,137))
				prop(town,"Swing",Vector3(-21,0,140))
			1:
				for x in [-12,0,12]:prop(town,"HeatExchange",Vector3(x,0,124))
				prop(town,"Steps716",Vector3(0,0,136.2))
				prop(town,"Pipe24",Vector3(-32,0,136))
				prop(town,"Slide515",Vector3(-31,0,143.9))
			2:
				flats(town,0,124)
				prop(town,"Pavilion",Vector3(-32,0,138))
				pad(town,Vector3(0,0,147),Vector3(5,high,126))
				for j in 5:prop(town,"Seat",Vector3(-9+j*5,0,135))
			3:
				for x in [-10,0,10]:prop(town,"Tower",Vector3(x,0,124))
				prop(town,"Slide716",Vector3(0,0,135.4))
				prop(town,"Steps716",Vector3(10,0,135.4))
				for j in 4:prop(town,"Floe",Vector3(-28+j*7,0,149))
		prop(town,["Boiler","HeatExchange","School","Tower"][i],Vector3(43,0,115),-PI/2)
		prop(town,"Annex",Vector3(-38,0,113),PI/2)
		prop(town,"Van",Vector3(9,0,103))
		prop(town,"Lamp",Vector3(-16,0,117))
		prop(town,"Cover2",Vector3(25,0,131))
		prop(town,"Drums",Vector3(37,0,98))
		pad(town,Vector3(22,0,107),Vector3(42,7.16,115))
		pad(town,Vector3(-10,high,123),Vector3(-38,3.81,113))
		zip(town,Vector3(0,high,122),Vector3(0,3.41,29),32.)
		zip(town,Vector3(44,7.16,114),Vector3(112,3.81,38),29.)
		# The inner ring has gaps between roofs and four ground approaches.
		for j in range(-1,2):prop(town,"Garage"+str(2+j),Vector3(j*6,0,28))
		prop(town,"PloughBank",Vector3(6,0,35.47))
		prop(town,"Cover1",Vector3(-6,3.41,28))
		pad(town,Vector3(6,3.41,26),Vector3(28,3.41,0))
		prop(town,"Cover3",Vector3(11,0,10),PI/4)
		prop(town,"Lamp",Vector3(-12,0,24))
		prop(town,"Van",Vector3(-17,0,53),PI/4)
		prop(town,"Cover2",Vector3(9,0,82))
		pad(town,Vector3(-18,0,78),Vector3(-4,3.41,30))
		hill(town,25,61,17,5)
		hill(town,80,85,29,9)
		hill(town,111,155+i*6,22-i,6+i)
		hill(town,159+i*3,116,14,4+i)
		hill(town,-41,173,15,4+i)
		for point in [Vector2(52,54),Vector2(59,115),Vector2(94,187),Vector2(110,196) if i==2 else Vector2(134,157),Vector2(198,107),Vector2(66,193),Vector2(-30,84),Vector2(-31,32),Vector2(18,144)]:
			for j in 7:
				var pos=Vector3(point.x+sin(j*2.4+i)*j*1.6,0,point.y+cos(j*2.4+i)*j*1.6)
				prop(town,["Spruce","Birch","Fir"][j%3],pos,j)
		match i:
			0:
				estate(town)
				fort(town)
			1:factory(town)
			2:rink(town)
			3:forest(town)
		landmarks(town,i)
		border(town)
	if DisplayServer.get_name()!="headless":build_storm()
	shrink(0.)
	prop($Geometry,"Pavilion",Vector3.ZERO)
	prop($Geometry,"Snowman",Vector3(0,0,1))

func solid(parent,at,size):
	var body=StaticBody3D.new()
	var shape=CollisionShape3D.new()
	shape.shape=BoxShape3D.new()
	shape.shape.size=size
	body.add_child(shape)
	body.position=at
	parent.add_child(body)
	return body

func flats(town,x,z):
	var block=prop(town,"Flats",Vector3(x,0,z))
	solid(block,Vector3(0,8.605,0),Vector3(32,17.21,12))

func estate(town):
	for z in [135,174]:
		flats(town,75,z)
		for x in [65,85]:
			prop(town,"Cover2",Vector3(x,17.21,z-3))
			prop(town,"Lamp",Vector3(x-1,0,z+9))
	for j in 4:
		prop(town,"Garage"+str(j),Vector3(48,0,148+j*6),PI/2)
		prop(town,"Seat",Vector3(61+j*6,0,164),PI)
	prop(town,"Play0",Vector3(75,0,154))
	prop(town,"Swing",Vector3(64,0,151))
	prop(town,"Snowman",Vector3(84,0,158))
	prop(town,"Van",Vector3(54,0,184))
	prop(town,"PloughBank",Vector3(55.47,0,154),PI/2)
	pad(town,Vector3(48,3.41,149),Vector3(65,17.21,136))
	pad(town,Vector3(84,0,151),Vector3(77,17.21,173))
	zip(town,Vector3(79,17.21,171),Vector3(79,17.21,138),21.)
	zip(town,Vector3(75,17.21,132),Vector3(78,16.22,85),28.)
	prop(town,"Annex",Vector3(118,0,108))
	zip(town,Vector3(118,3.81,109),Vector3(144,7.22,144),24.)
	prop(town,"School",Vector3(160,0,80))
	prop(town,"Slide716",Vector3(153,0,92.5))
	pad(town,Vector3(132,0,71),Vector3(150,7.16,80))
	zip(town,Vector3(170,7.16,82),Vector3(184,7.22,144),30.)
	for x in [136,184]:
		for z in [59,78,97]:prop(town,"Pavilion",Vector3(x,0,z))

func factory(town):
	prop(town,"Boiler",Vector3(148,0,65))
	prop(town,"Boiler",Vector3(192,0,65),PI)
	prop(town,"Pipe24",Vector3(170,0,65))
	prop(town,"Steps515",Vector3(166,0,72.4))
	prop(town,"Slide515",Vector3(174,0,57.6),PI)
	prop(town,"HeatExchange",Vector3(153,0,88))
	prop(town,"Van",Vector3(177,0,84),PI/2)
	for j in 5:
		prop(town,"Garage"+str(j),Vector3(183,0,89+6*j),PI/2)
		prop(town,["Drums","Stock","Tyres"][j%3],Vector3(135+7*j,0,50),j)
		prop(town,"Lamp",Vector3(133+14*j,0,79))
	zip(town,Vector3(82,16.22,85),Vector3(142,7.16,67),28.)
	pad(town,Vector3(127,0,72),Vector3(145,7.16,67))
	pad(town,Vector3(196,0,84),Vector3(194,7.16,66))
	zip(town,Vector3(197,7.16,65),Vector3(184,7.22,144),30.)
	for z in [144,168]:
		for x in [148,172]:
			prop(town,"Boiler",Vector3(x,0,z))
			prop(town,"Lamp",Vector3(x-9,0,z+8))
			prop(town,"Drums",Vector3(x,0,z+10))
	prop(town,"Tower",Vector3(184,0,144))
	for j in 6:
		prop(town,"Pipe24",Vector3(56+24*j,0,188))
		prop(town,"Van",Vector3(57+j*24,0,196),PI/2)
	prop(town,"Steps515",Vector3(63,0,180.1),PI)
	prop(town,"Slide515",Vector3(176,0,195.9))
	zip(town,Vector3(82,5.16,188),Vector3(80,16.22,87),33.)
	pad(town,Vector3(96,5.16,188),Vector3(136,5.16,188))
	pad(town,Vector3(158,0,185),Vector3(170,7.16,169))
	for j in 6:
		prop(town,"HeatExchange",Vector3(60+j%3*13,0,134+int(j/3)*22))
		prop(town,"Stock",Vector3(59+j%3*13,0,143+int(j/3)*22))
	zip(town,Vector3(64,7.16,136),Vector3(143,7.16,145),30.)
	pad(town,Vector3(88,0,172),Vector3(84,7.16,156))

func landmarks(town,i):
	prop(town,"Tower",Vector3(80,9,85))
	pad(town,Vector3(105,0,104),Vector3(80,16.22,85))
	for j in 12:
		var angle=TAU*j/12.
		var at=Vector3(80+cos(angle)*34,0,85+sin(angle)*34)
		prop(town,["Lamp","Birch","Cover1","Fir"][j%4],at,angle)
	# Distinct approaches to the central square.
	prop(town,["Pavilion","HeatExchange","Play2","Tower"][i],Vector3(39,0,39))
	prop(town,"Snowman",Vector3(35,0,46))
	prop(town,["Swing","Stock","Van","Drums"][i],Vector3(44,0,28))
	prop(town,"Play"+str((i+1)%3),Vector3(28,0,41))
	prop(town,"Lamp",Vector3(33,0,34))
	prop(town,"Seat",Vector3(40,0,31))
	prop(town,"Floe",Vector3(16,0,43))
	prop(town,"Floe",Vector3(16,0,52))
	prop(town,["Lookout","Garage5","Fir","Play1"][i],Vector3(25,5,61))
	prop(town,"Cover2",Vector3(25,5,58))
	prop(town,"Stock",Vector3(4,0,52))
	prop(town,"Tyres",Vector3(5,0,56))
	prop(town,"Snowbank",Vector3(10,0,68))
	prop(town,["Pavilion","Boiler","Annex","Spruce"][i],Vector3(44,0,84))
	prop(town,"Van",Vector3(106,0,119),PI/4)
	prop(town,"Lamp",Vector3(114,0,124))
	prop(town,"Drums",Vector3(119,0,120))
	prop(town,"Stock",Vector3(100,0,126))
	# Roadside furniture and snowbanks break up the long sightlines.
	for j in 10:
		var x=-18 if j%2 else 18
		var z=42+j*12
		prop(town,["Lamp","Snowbank","Stock","Seat","Snowman"][(j+i)%5],Vector3(x,0,z),PI/2)
		prop(town,"Birch",Vector3(x+3,0,z+2))
	for j in 10:
		var x=12+j*20
		prop(town,"Snowbank",Vector3(x,0,205),j)
		prop(town,"Spruce",Vector3(x+5,0,203))
		prop(town,"Lamp",Vector3(x-2,0,205))
	for j in 5:
		prop(town,"Cover2",Vector3(12+j*3,0,16+j*3),PI/4)
		prop(town,["Tyres","Stock","Seat","Drums"][(i+j)%4],Vector3(61+j*12,0,33+3*sin(j)))
		prop(town,"Lamp",Vector3(61+j*12,0,29))

func rink(town):
	# A frozen lake, a skate rental court and a hillside grandstand.
	for x in 8:
		for z in 6:prop(town,"Floe",Vector3(133+x*7,0,133+z*9.12))
	for j in 9:
		for z in [125,186]:
			prop(town,"Seat",Vector3(130+j*7,0,z),PI if z>150 else 0)
			prop(town,"Lamp",Vector3(130+j*7,0,z+(3 if z>150 else -3)))
	for x in [125,191]:
		prop(town,"Tower",Vector3(x,0,155))
		for z in [135,176]:prop(town,"Pavilion",Vector3(x,0,z))
		for z in [143,167]:prop(town,"Fence12",Vector3(x,0,z),PI/2)
		pad(town,Vector3(x+5,0,145),Vector3(x,7.22,155))
	zip(town,Vector3(125,7.22,155),Vector3(191,7.22,155),30.)
	zip(town,Vector3(125,7.22,152),Vector3(78,16.22,85),28.)
	for j in 3:
		prop(town,"Cover3",Vector3(145+j*12,0,150+8*(j%2)),PI/2)
		prop(town,"Play"+str(j),Vector3(62+j*13,0,159))
		prop(town,"Swing",Vector3(62+j*13,0,148))
	prop(town,"School",Vector3(74,0,177))
	prop(town,"FireEscape",Vector3(65.1,0,183.18),-PI/2)
	prop(town,"Slide716",Vector3(83,0,189.5))
	pad(town,Vector3(53,0,155),Vector3(69,7.16,178))
	zip(town,Vector3(86,7.16,177),Vector3(123,7.22,157),23.)
	for x in [144,180]:
		flats(town,x,88)
		for j in 4:prop(town,"Garage"+str(j),Vector3(x-9+j*6,0,53))
		pad(town,Vector3(x,0,66),Vector3(x,17.21,86))
	zip(town,Vector3(180,17.21,91),Vector3(191,7.22,152),28.)
	zip(town,Vector3(143,17.21,85),Vector3(82,16.22,84),30.)

func forest(town):
	# Slalom across the ridge, then a short jump onto the service road.
	for j in 3:
		var x=131+j*29
		var z=157+18*(j%2)
		hill(town,x,z,18,8)
		prop(town,"Tower",Vector3(x,8,z))
		pad(town,Vector3(x,0,z-26),Vector3(x,15.22,z))
		if j>0:zip(town,Vector3(x-27,15.22,332-z),Vector3(x-2,15.22,z),24.)
		for k in 6:
			prop(town,"Spruce",Vector3(x-10+4*k,0,198),k)
			prop(town,"Birch",Vector3(x+9,0,133-k*6),k)
	zip(town,Vector3(130,15.22,156),Vector3(81,16.22,85),31.)
	for j in 5:
		var x=62+j*12
		prop(town,"Pavilion",Vector3(x,0,127))
		prop(town,"Snowman",Vector3(x-4,0,133))
		prop(town,"Lamp",Vector3(x+5,0,134))
		for k in 4:prop(town,"Fir",Vector3(x+sin(k*5.)*4,0,141+11*k),j)
	prop(town,"Annex",Vector3(75,0,188))
	pad(town,Vector3(76,0,167),Vector3(75,3.81,188))
	zip(town,Vector3(77,3.81,186),Vector3(130,15.22,159),27.)
	for j in 7:
		prop(town,"Van",Vector3(128+10*j,0,63),PI*.5)
		prop(town,"Tyres",Vector3(127+10*j,0,68))
		prop(town,"Garage"+str(j%6),Vector3(142,0,77+j*6),-PI/2)
	prop(town,"PloughBank",Vector3(134.53,0,89),-PI/2)
	zip(town,Vector3(140,3.41,90),Vector3(78,16.22,84),25.)
	pad(town,Vector3(142,3.41,106),Vector3(131,15.22,157))

func fort(town):
	for x in [144,184]:
		for z in [144,184]:
			prop(town,"Tower",Vector3(x,0,z))
			var left=x==144
			var near_z=z==144
			var wx=x+(9.45 if left else -9.45)
			prop(town,"WallLanding",Vector3(wx,0,z),0 if near_z else PI).scale.x=1.13
			prop(town,"Wall10",Vector3(x,0,z+(9.45 if near_z else -9.45)),PI/2).scale.x=1.13
			prop(town,"Steps540" if left else "Slide540",Vector3(wx,0,z+(7.94 if near_z else -7.94)),0 if near_z else PI)
			prop(town,"Lamp",Vector3(x-6,0,z+6))
			prop(town,"Cover3",Vector3(x+7,0,z-7),PI/2)
		prop(town,"Arch",Vector3(x,0,164),PI/2)
		prop(town,"Arch",Vector3(164,0,x))
	prop(town,"Pavilion",Vector3(164,0,164))
	prop(town,"Stock",Vector3(158,0,160))
	prop(town,"Snowman",Vector3(169,0,168))
	pad(town,Vector3(156,0,167),Vector3(144,7.22,184))
	pad(town,Vector3(172,0,161),Vector3(184,7.22,144))
	zip(town,Vector3(144,7.22,184),Vector3(184,7.22,184),22.)
	zip(town,Vector3(144,7.22,181),Vector3(90,17.21,174),26.)

func border(town):
	solid(town,Vector3(0,49,210.5),Vector3(422,102,1))
	for j in range(-9,9):
		var x=(j+.5)*420./18
		var fence=prop(town,"Fence24",Vector3(x,0,210))
		fence.scale.x=420./432
		fence.get_node("Collision0").disabled=true
		if DisplayServer.get_name()=="headless":continue
		prop(town,"Lamp",Vector3(x,0,216))
		prop(town,"Birch",Vector3(x-6,0,219))
		prop(town,"Fir",Vector3(x+5,0,225))
		if j%3==0:
			for k in 3:prop(town,"Garage"+str(k),Vector3(x+6*k,0,233),PI)
		else:prop(town,"Van",Vector3(x,0,228),PI/2)
	if DisplayServer.get_name()=="headless":return
	for j in range(-7,8):
		if j%3:prop(town,"Flats",Vector3(j*34,0,252+7*cos(j*3)),PI)
		else:prop(town,"Boiler",Vector3(j*34,0,254),PI)
		for k in 5:prop(town,"Spruce",Vector3(j*34+k*6,0,265+sin(k+j)*4),k)
		prop(town,"Flats",Vector3(j*37+12,0,287),PI/2 if j%2 else 0)
