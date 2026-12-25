extends SceneTree
var p
var failures=0
var climbed=false
func _initialize():run.call_deferred()

func check(ok,label):
	if !ok:failures+=1
	print("PASS " if ok else "FAIL ",label," at ",p.position)

func move(n,flags):
	for i in n:
		p.move_local([i,Vector2.ZERO,0.,0.,flags,7,0])
		if p.motion.ledge.frame:climbed=true
		await physics_frame

func jump(x,z=.4):
	p.spawn(Vector3(x,.02,z),0)
	climbed=false
	await move(5,0)
	await move(1,1)
	await move(11,0)

func run():
	var a=preload("res://Maps/arena.gd").new()
	root.add_child(a)
	a.box(Vector3(0,-1,0),Vector3(70,2,70))
	a.box(Vector3(0,1.4,-2),Vector3(5,2.8,4))
	a.box(Vector3(7,2.25,-2),Vector3(5,4.5,4))
	a.box(Vector3(-7,1.4,-2),Vector3(5,2.8,4))
	a.box(Vector3(-7,4.15,-2),Vector3(5,.25,4))
	a.box(Vector3(14,1.4,-.12),Vector3(5,2.8,.24))
	p=preload("res://Player/player.tscn").instantiate()
	root.add_child(p)
	await jump(0)
	await move(4,1)
	check(p.motion.ledge.frame>0 and p.position.y<2.8,"double jump begins a gradual climb")
	var saved=p.pack()
	await move(22,1)
	var final=p.position
	check(p.motion.grounded and p.position.y>2.79 and p.position.z<-.34,"land and do not auto-hop on held second press")
	p.receive(saved)
	await move(22,1)
	check(final.distance_to(p.position)<.01,"mid-climb network restore")
	for x in [7,-7,14,21]:
		await jump(x)
		await move(1,1)
		await move(55,0)
		check(!climbed and p.motion.grounded and p.position.y<.03,"reject high, blocked, narrow or missing top "+str(x))
	await jump(0,1.25)
	await move(1,1)
	check(!climbed,"out of horizontal reach")
	await jump(0)
	await move(16,0)
	await move(1,1)
	check(!climbed,"late second press")
	p.spawn(Vector3(0,.02,.4),0)
	await move(5,0)
	await move(64,1)
	check(!climbed and p.position.y>.4,"holding jump keeps bunny hops")
	p.spawn(Vector3(0,.02,1.15),0)
	climbed=false
	await move(5,0)
	for i in 45:
		var flags=3|p.motion.ledge.PRESS if i in [0,13] else 2
		p.move_local([i,Vector2.UP,0.,0.,flags,7,0])
		if p.motion.ledge.frame:climbed=true
		await physics_frame
	check(climbed and p.motion.grounded and p.position.y>2.79,"running against a wall at full speed")
	quit(failures)
