extends RefCounted
# Test layout. A pair of forked approaches converges at the fort.
const targets=[[Vector3(-46,0,-16),Vector3(-38,0,16)],[Vector3(-4,0,17),Vector3(10,0,-16)],[Vector3(50,0,2)]]
const spawns=[[-66.,-25.],[-13.,20.],[31.,66.]]
const gates=[-19.,26.]
const extents=Vector2i(74,46)
const flank_offsets=[[6.,-3.],[-5.,4.]]
const plaster=Color("abb9cb")
const snow=Color("c4cfda")
const trim=Color("597292")
const ice=Color("80c5e1")
const accent=Color("ecb461")
var plow=preload("res://Maps/plow.gd").new()
var arena
var doors=[]
var opened=-1

func brick(x,z,w,d,h,col=plaster,base=0.,surface=""):
	var size=Vector3(w,h,d)
	var pos=Vector3(x,base+h*.5,z)
	var node=arena.box(pos,size)
	if surface!="":node.add_to_group(surface)
	if arena.visual:arena.proxy(node,size,col)
	arena.register_bounds(pos,size,Vector3.ZERO)
	return node

func build(a):
	arena=a
	if a.visual:
		var env=WorldEnvironment.new()
		env.environment=Environment.new()
		env.environment.background_mode=Environment.BG_COLOR
		env.environment.background_color=Color("a7bdd3")
		env.environment.ambient_light_source=Environment.AMBIENT_SOURCE_COLOR
		env.environment.ambient_light_color=Color("c4d2ec")
		env.environment.ambient_light_energy=.44
		a.add_child(env)
		var sun=DirectionalLight3D.new()
		sun.rotation_degrees=Vector3(-52,-34,0)
		sun.light_energy=.38
		sun.shadow_enabled=true
		sun.directional_shadow_max_distance=110
		a.add_child(sun)
	brick(0,0,2*extents.x+4,2*extents.y+4,2,snow,-2,"snow")
	for side in [-1,1]:
		brick((extents.x+1)*side,0,2,2*extents.y+4,12,trim)
		brick(0,(extents.y+1)*side,2*extents.x,2,12,trim)
		# Recessed exits keep the spawn line out of both long lanes.
		for x in [-59,-29,-9,16,35,61]:
			if (x==-9 and side<0) or (x==16 and side>0):
				brick(x,side*3.7,2,3.4,3.2,trim)
			else:brick(x,side*5.5,2,5,3.2,trim)
	for i in gates.size():
		var x=gates[i]
		var parts=[]
		for side in [-1,1]:
			var shift=flank_offsets[i][int(side>0)]
			var flank=x+shift
			brick(flank,side*25.5,2,13,12,trim)
			brick(flank,side*43,2,6,12,trim)
			parts.append(make_gate(flank,side*36,8.))
			brick(x,side*6.5,2,6,12,trim)
			brick(x+shift*.5,side*10,absf(shift)+2,1,12,trim)
			parts.append(make_gate(flank,side*14.75,8.5))
		parts.append(make_gate(x,0.,7.))
		doors.append(parts)
	depot()
	rink()
	keep()
	outer_routes()
	for pos in [[-65,9],[-64,-9],[-56,18],[-54,-12],[-52,5],[-31,-8],[-25,9],[-13,-10],[-12,9],[0,-12],[10,10],[18,-13],[17,11],[22,-7],[32,9],[43,-12],[48,16],[54,-12],[65,9],[66,-9]]:
		a.pile(pos[0],pos[1])
	if a.visual:
		for pair in spawns:
			for x in pair:a.Kit.model("front/beacon",a,Vector3(x,0,9.7))
	plow.enabled=false
	for pos in [[-55,-30],[-31,30],[-5,30],[14,-30],[38,-30],[61,34]]:
		a.pile(pos[0],pos[1])
	preload("res://Movement/transit.gd").build(a)
	unlock(0)

# Cross the roof east-west or follow the plow through the depot north-south.
func depot():
	for x in [-46.5,-37.5]:
		brick(x,0,2,10,3.1,trim)
	brick(-42,0,11,10,.5,plaster,3.1)
	arena.side_ramp(-52,0,3.6,9,1,false)
	arena.side_ramp(-32,0,3.6,9,-1,true)
	brick(-44,-4.5,4,1,1.05,snow,3.6)
	brick(-40,4.5,4,1,1.05,snow,3.6)
	# North loading bay: offset solid ends and a low snow wall.
	brick(-49.5,-17,1.6,4.5,2.4,trim)
	brick(-42.5,-15,1.6,4.5,2.4,trim)
	brick(-47,-11.6,4,1.3,1.17,snow,0.,"soft")
	brick(-53,-22,5,2,2.8)
	brick(-36,-20,3,7,3.2)
	# South switchback: short L-shaped bays with a flank behind each.
	brick(-41.5,17,1.5,5,2.25)
	brick(-40,19,4.5,1.4,1.2,snow,0.,"soft")
	brick(-34.5,15,1.5,5,2.25)
	brick(-36,13,4.5,1.4,1.2,snow,0.,"soft")
	brick(-49,15,2,8,2.8,trim)
	brick(-28,21,6,2,2.8,trim)
	brick(-32,-12,4,2,1.2,snow,0.,"soft")

# Ramps enter on opposite corners. The ice route passes below the bridge.
func rink():
	brick(3,0,22,8,.04,ice,0.,"ice")
	brick(12,-.75,2,4.5,2.7,trim)
	brick(2,0,6,17,.5,trim,2.9)
	for side in [-1,1]:
		brick(2,side*5.5,6,1.5,2.9)
		arena.side_ramp(2+side*7.5,side*6.5,3.4,9,-side,side>0)
		brick(2+side*2.5,-side*3,1,4,1.1,snow,3.4)
	# South stands with waist-high ends and a tall central partition.
	brick(-4,20.5,7,1.6,2.6,trim)
	brick(-7.8,17.4,1.5,1.6,2.5,trim)
	brick(-7.8,15,1.5,3.2,1.18,snow,0.,"soft")
	brick(-.2,15.8,1.5,4.8,1.18,snow,0.,"soft")
	brick(-12,21,3,7,3)
	brick(6,17,3,8,2.7)
	brick(-3,9,5,2,2.45)
	# The opposite site has a pair of tall baffles, with gaps at both ends.
	brick(7,-14,2,4,2.6)
	brick(13,-18,2,4,2.6)
	brick(9,-20,3,1.3,1.1,snow,0.,"soft")
	brick(11,-12,3,1.3,1.1,snow,0.,"soft")
	brick(2,-18,2,7,2.9,trim)
	brick(18,-21,4,3,2.8,trim)

# The final site has a sheltered back line, an arch and two side entrances.
func keep():
	brick(39,2,5,18,.5,trim,3.1)
	for side in [-1,1]:
		brick(39,2+side*6,5,3,3.1,trim)
		arena.ramp(39,2+side*14,5,3.6,10,side,false)
		brick(50,2+side*11,8,2,2.65)
		brick(57,2+side*16,3,8,3,trim)
		brick(45,2+side*19,6,2,1.3,snow,0.,"soft")
		brick(50+side*4,2-side,1.7,6,2.35,trim)
		brick(50+side*2,2-side*4,5.7,1.4,1.15,snow,0.,"soft")
	brick(60,2,2,5,2.8)
	brick(39,2,1,4,1.1,snow,3.6)

func outer_routes():
	ridge(-43,-1)
	channel(-43,1)
	ridge(6,1)
	channel(2,-1)
	ridge(46,-1)
	channel(49,1)
	for side in [-1,1]:
		brick(-61,side*29,3,8,2.6)
		brick(63,side*28,3,9,2.6)
		brick(55,side*25,8,2,1.4,snow,0.,"soft")

func ridge(x,side):
	brick(x,side*26,11,5,3)
	var wall_end=28.5
	var z=side*36
	brick(x,z,12,7,3)
	brick(x,side*(32.5+wall_end)*.5,5,32.5-wall_end,3)
	brick(x,side*39,7,1,1.1,snow,3.,"soft")
	arena.side_ramp(x-11,z,3,10,1,false)
	arena.side_ramp(x+11,z,3,10,-1,true)
	brick(x-9,side*43,4,6,2.6,trim)

func channel(x,side):
	brick(x,side*36,29,8,.04,ice,0.,"ice")
	brick(x-8,side*32,3,7,2.6)
	brick(x+6,side*41,4,7,2.6)
	brick(x+3,side*30,7,2,1.3,snow,0.,"soft")

func make_gate(x,z,width):
	var size=Vector3(1.,12.,width)
	var door=arena.box(Vector3(x,6,z),size)
	if arena.visual:arena.proxy(door,size,accent)
	return door

func unlock(stage):
	if stage==opened:return
	opened=stage
	for i in doors.size():
		for door in doors[i]:
			if arena.grid.region.has_area():
				var half=door.get_child(0).shape.size.z*.5-.5
				for z in range(ceili(door.position.z-half),floori(door.position.z+half)+1):
					arena.grid.set_point_solid(Vector2i(door.position.x,z),i>=stage)
			door.visible=i>=stage
			door.collision_layer=1 if i>=stage else 0
func transition_gate(index):
	for i in doors.size():
		for door in doors[i]:
			door.visible=i!=index
			door.collision_layer=1 if i!=index else 0
			var half=door.get_child(0).shape.size.z*.5-.5
			for z in range(ceili(door.position.z-half),floori(door.position.z+half)+1):
				arena.grid.set_point_solid(Vector2i(door.position.x,z),i!=index)
	opened=-2
