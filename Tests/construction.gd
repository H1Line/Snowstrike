extends SceneTree

var fails=0
func _initialize():run.call_deferred()

func check(ok,label):
	if !ok:
		fails+=1
		print("FAIL ",label)

func run():
	var g=preload("res://MatchManager/match.gd").new()
	root.add_child(g)
	g.set_physics_process(false)
	g.chosen_mode=5
	g.host(0,false)
	g.rules.prep=0
	await physics_frame
	await physics_frame
	var p=g.players[1]
	var level=g.arena.level
	var wood=level.timber
	p.spawn(Vector3(0,.1,189),0)
	g.build_requested(1,g.serial,0,0.,0.)
	var wall=Vector4i(0,0,70,0)
	check(wood.pieces.has(wall),"square wall")
	g.tick+=6
	g.build_requested(1,g.serial,4,.28,.2)
	check(wood.pieces[wall].mask!=15,"edit")
	g.tick+=6
	g.build_requested(1,g.serial,4,.28,.2)
	check(wood.pieces[wall].mask==15,"restore missing panel")
	g.tick+=6
	g.build_requested(1,g.serial,1,0.,.6)
	var floor_key=Vector4i(0,1,69,1)
	check(wood.pieces.has(floor_key),"floor supported by wall")
	var replica=preload("res://Maps/timber.gd").new()
	root.add_child(replica)
	replica.read(wood.pack())
	check(replica.pieces.size()==2,"replication")
	replica.free()
	for i in 4:wood.damage(wall,18)
	check(wood.pieces.is_empty(),"cascade")
	g.tick+=6
	g.build_requested(1,g.serial,1,0.,.6)
	check(wood.pieces.is_empty(),"floating placement")
	g.tick+=6
	g.build_requested(1,g.serial,0,0.,0.)
	check(wood.pieces.has(wall),"rebuild wall")
	for yaw in [.28,-.28]:
		g.tick+=6
		g.build_requested(1,g.serial,4,yaw,-.45)
	check(wood.pieces.is_empty(),"editing out both supports")
	for kind in [1,2,3]:
		g.tick+=6
		g.build_requested(1,g.serial,kind,0.,0.)
		check(wood.pieces.size()==1,"build "+str(kind))
		wood.clear()
	g.tick+=6
	g.build_requested(1,g.serial,2,0.,0.)
	g.tick+=6
	p.position=Vector3(0,2.7,186.3)
	g.build_requested(1,g.serial,1,0.,0.)
	p.spawn(Vector3(0,.1,189),0)
	for i in 95:
		p.move_local([0,Vector2.UP,0.,0.,0,7,0])
		await physics_frame
	check(p.position.y>2.7 and p.position.z<184 and p.motion.grounded,"walk from stairs onto floor")
	wood.clear()
	p.spawn(Vector3(0,11,189),0)
	for i in 90:
		g.simulate(p)
		await physics_frame
		if p.motion.grounded:break
	check(p.hp<100 and p.hp>0,"fall damage")
	p.spawn(Vector3(0,.1,160),0)
	for i in 136:
		p.move_local([0,Vector2.ZERO,0.,0.,0,7,0])
		await physics_frame
	check(p.motion.transit.gliding and p.position.y>35 and p.velocity.y>=-2.01,"launch and glide")
	for i in 25:
		p.move_local([0,Vector2.RIGHT,0.,0.,0,7,0])
		await physics_frame
	check(p.position.x>2,"glide steering")
	print("Construction and flight failures ",fails)
	quit(fails)
