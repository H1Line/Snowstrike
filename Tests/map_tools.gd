extends SceneTree
var failures=0
var map
func check(ok,label):
	if !ok:failures+=1
	print("PASS " if ok else "FAIL ",label)
func insert(scene,parent):
	var n=load("res://Level/Scenes/"+scene+".tscn").instantiate()
	parent.add_child(n,true)
	n.owner=map
	return n
func _initialize():run.call_deferred()
func run():
	map=preload("res://Level/MapTemplate.tscn").instantiate()
	root.add_child(map)
	check(!map.validate().is_empty(),"empty template rejected")
	var first=insert("Sector",map.get_node("Sectors"))
	var last=insert("Sector",map.get_node("Sectors"))
	last.order=10
	last.position.x=20
	last.final_sector=true
	for section in [first,last]:
		insert("SectorBoundary",section)
		insert("TeamSpawn",section).position.x=-6
		var b=insert("TeamSpawn",section)
		b.team=1
		b.position.x=6
		insert("SnowSurface",section)
	var z=insert("CaptureZone",first)
	insert("FinalCaptureZone",last)
	var bounds=first.get_node("SectorBoundary")
	bounds.position.x=-3
	bounds.box_size=Vector3(26,20,20)
	z.box_size=Vector3(10,4,6)
	var block=insert("Block",map.get_node("Geometry"))
	block.position=Vector3(0,1,7)
	block.box_size=Vector3(8,2,1)
	var other=insert("Block",map.get_node("Geometry"))
	other.position=Vector3(0,1,-7)
	check(other.box_size.x==4 and other.edit_box().shape.size.x==4,"block shapes are independent")
	check(last.get_node("SectorBoundary").box_size.x==20,"independent sector bounds")
	var gate=insert("SectorGate",first)
	gate.position.x=10
	gate.destination=last
	var pad=insert("JumpPad",first)
	pad.position.x=-6
	var generator=insert("Generator",first)
	generator.targets.append(pad)
	var rope=insert("Zipline",first)
	var wall=insert("DestructibleSnowWall",first)
	wall.position.z=5
	for scene in ["Interactable","Snowplow","IceSurface","HopeHorn"]:
		insert(scene,last)
	check(map.validate().is_empty(),"components only, no map script")
	z.key="dup"
	pad.key="dup"
	gate.destination=first
	check(map.validate().size()>=2,"duplicate keys and broken link")
	z.key=""
	pad.key=""
	gate.destination=last
	var replacement=Node3D.new()
	replacement.name="Replacement"
	var custom=PackedScene.new()
	custom.pack(replacement)
	replacement.free()
	pad.model=custom
	map.scene_file_path=""
	var packed=PackedScene.new()
	check(packed.pack(map)==OK and ResourceSaver.save(packed,"user://snowstrike_automated_map.tscn")==OK,"save composed template")
	map.free()
	var g=preload("res://MatchManager/match.gd").new()
	g.assault_map=load("user://snowstrike_automated_map.tscn")
	root.add_child(g)
	g.set_physics_process(false)
	g.chosen_mode=3
	g.host(0,false)
	await physics_frame
	await physics_frame
	var level=g.arena.level
	check(g.phase=="play" and level.errors.is_empty() and level.sections.size()==2,"reload custom level")
	if g.phase!="play":
		quit(1)
		return
	level.activate(0,-1)
	check(level.within(Vector3(-15,0,0)) and !level.within(Vector3(-17,0,0)),"moved and resized boundary survives save")
	check(level.occupied(Vector3(4,0,0))==[0] and level.occupied(Vector3(6,0,0)).is_empty(),"resized capture volume survives save")
	block=level.get_node("Geometry/Block")
	check(block.get_node("Visual").mesh.size==Vector3(8,2,1) and block.edit_box().shape.size==block.box_size,"block mesh matches collision after save")
	var ray=PhysicsRayQueryParameters3D.create(Vector3(3,3,7),Vector3(3,0,7),1)
	var hit=level.get_world_3d().direct_space_state.intersect_ray(ray)
	check(hit.get("collider")==block,"resized block has a solid top")
	pad=level.pads[0]
	check(pad.has_node("Visual/Replacement") and pad.force>0,"replace visual without touching gameplay")
	generator=level.devices[0]
	generator.use()
	check(!pad.enabled,"linked toggle")
	level.reset()
	var p=g.players[1]
	p.team=0
	g.spawn(p)
	p.motion.grounded=true
	p.move_local([0,Vector2.ZERO,0.,0.,0,7,0])
	check(p.velocity.y>12,"custom pad")
	p.position=Vector3.ZERO
	p.motion.grounded=true
	p.move_local([1,Vector2.ZERO,0.,0.,64,7,0])
	check(p.motion.transit.active==0 and p.position.y>0,"board cable during pad cooldown")
	for tick in range(2,22):
		p.move_local([tick,Vector2.ZERO,0.,0.,0,7,0])
		await physics_frame
	check(p.motion.transit.active==0 and p.position.x>0,"custom zipline")
	wall=level.devices[1]
	wall.hit_snow(wall.settings.durability)
	check(!wall.visible and wall.get_node("Body").collision_layer==0,"wall broken")
	var snapshot=level.pack()
	level.reset()
	level.read(snapshot)
	check(!wall.visible,"device replication")
	quit(failures)
