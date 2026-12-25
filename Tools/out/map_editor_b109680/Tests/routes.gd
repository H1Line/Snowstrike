extends SceneTree
var p
var arena
var fails=0
func check(ok,label):
	if !ok:fails+=1
	print("PASS " if ok else "FAIL ",label," ",p.position)
func _initialize():
	run.call_deferred()
func move(n,keys=2,dir=Vector2.RIGHT):
	for i in n:
		p.motion.tick(p,[i,dir,0.0,0.0,keys],1.0)
		await physics_frame
func run():
	arena=preload("res://Maps/arena.gd").new()
	root.add_child(arena)
	arena.build(0)
	p=preload("res://Player/player.tscn").instantiate()
	root.add_child(p)
	for side in [-1,1]:
		var dir=Vector2(-side,0)
		p.spawn(Vector3(side*31,.08,-16),0)
		await physics_frame
		await move(144,2,dir)
		check(p.position.y>2.7 and absf(p.position.x)<17,"roof ascent")
		await move(1,3,dir)
		await move(47,2,dir)
		check(p.position.y>2.74 and p.motion.grounded,"jump to second garage")
		await move(1,3,dir)
		await move(47,2,dir)
		check(p.position.y>2.91 and absf(p.position.x)<3,"jump to arch")
		p.spawn(Vector3(side*21,.08,14),0)
		await move(8,2,Vector2.DOWN)
		check(p.motion.ice,"ice alley")
		await move(1,3,Vector2.DOWN)
		await move(12,2,Vector2.DOWN)
		check(p.is_on_wall(),"rebound wall")
		await move(1,1,Vector2.UP)
		check(p.velocity.z< -6 and p.velocity.y>7,"rebound jump")
		p.spawn(Vector3(side*16,.1,-4),0)
		await move(7,0,Vector2.ZERO)
		check(arena.drift_at(p.position)>=0,"lower pickup")
		p.spawn(Vector3(side*17,2.85,-16),0)
		await move(7,0,Vector2.ZERO)
		check(arena.drift_at(p.position)>=0,"upper pickup")
		p.spawn(Vector3(side*2,.05,-16),0)
		await move(7,0,Vector2.ZERO)
		check(arena.drift_at(p.position)>=0 and p.motion.grounded,"under arch")
		for lane in [-21,-7,7,20]:
			p.spawn(Vector3(side*31,.08,lane),0)
			await move(280,2,dir)
			check(p.position.x*side<0,"open crossing "+str(lane))
		p.spawn(Vector3(side*30,.08,0),0)
		await physics_frame
		var los=arena.get_world_3d().direct_space_state.intersect_ray(PhysicsRayQueryParameters3D.create(p.eye(),Vector3(-side*30,1.57,0),1))
		check(!los.is_empty(),"spawn cover")
		p.spawn(Vector3(side*31,.08,0),0)
		await move(31,2,dir)
		await move(1,6,dir)
		await move(1,15,dir)
		check(!p.motion.air_dash and p.velocity.y>8 and absf(p.velocity.x)>14,"slide hop into dash")
	arena.free()
	arena=preload("res://Maps/arena.gd").new()
	root.add_child(arena)
	arena.build(3)
	p.spawn(Vector3(-16,.08,13),0)
	await move(42)
	await move(23,6)
	check(p.position.x> -9.4 and p.motion.duck,"training gate slide")
	p.spawn(Vector3(-22,.05,-13),0)
	await move(104)
	check(p.position.y>=2 and p.position.x> -11,"training stairs")
	print("FAILURES ",fails)
	quit(fails)