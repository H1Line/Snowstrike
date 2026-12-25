extends SceneTree
const Body=preload("res://Player/player.tscn")
const Snow=preload("res://Snowballs/simulation.gd")
var sim=Snow.new()
var players={}
var fails=0
func _initialize():run.call_deferred()

func check(ok,label):
	if !ok:fails+=1
	print("PASS " if ok else "FAIL ",label)

func spawn(id,team,point):
	var p=Body.instantiate()
	root.add_child(p)
	p.uid=id
	p.team=team
	p.configure([[8,5,0,2,9,9,7],[1,3,4,5]])
	p.spawn(point,0.)
	p.effects.times.clear()
	players[id]=p
	return p

func advance():
	sim.step(1./60,root.world_3d.direct_space_state,players)

func run():
	var source=spawn(1,0,Vector3.ZERO)
	var target=spawn(2,1,Vector3(0,0,-28))
	var ally=spawn(3,0,Vector3(0,0,-10))
	await physics_frame
	check(source.owned==[7,8,0,9],"only one item per class")
	check(source.C.at_slot([7,0,9],2)==-1 and source.C.at_slot([7,0,9],3)==0,"empty primary does not shift other keys")
	for key in sim.RESPONSE_KEYS:
		if key in [KEY_W,KEY_A,KEY_S,KEY_D] or key<KEY_A or key>KEY_Z:fails+=1
	source.slot=9
	sim.hit.connect(func(p,amount,_owner):p.hp-=amount)
	for k in [0,1,3,4,5]:
		source.kind=k
		source.cool=0.
		source.stock[9]=3
		var amount=source.bag[k]
		check(sim.launch(source) and source.stock[9]==2 and source.bag[k]==amount-int(k!=0),"guided ammo "+str(k))
		sim.balls.clear()
	source.kind=4
	source.cool=0.
	sim.launch(source)
	advance()
	check(!sim.warning(target) and !sim.warning(ally),"no early or friendly warning")
	for i in 180:
		target.position.x+=.071
		if i>82 and i%5==0:print("cross ",i," ",sim.balls[sim.serial][0]," ",sim.balls[sim.serial][1]," position ",target.position," ",sim.warning(target))
		advance()
		if sim.balls.is_empty():break
	print("cross hp ",target.hp," pos ",target.position," ",sim.balls)
	check(target.hp==82 and target.effects.times.has("cold") and target.position.x>5.,"tracks strafing target, preserves frost")
	target.spawn(Vector3(0,0,-15),0)
	target.effects.times.clear()
	source.cool=0.
	source.kind=0
	sim.launch(source)
	advance()
	var alert=sim.warning(target)
	var client=Snow.new()
	client.balls=sim.snapshot()
	check(alert and client.warning(target)==alert and !client.warning(source) and !client.warning(ally),"targeted snapshot")
	if alert:
		check(!sim.deflect(3,alert.id,alert.key) and !sim.deflect(2,alert.id,KEY_W),"wrong player or key")
		check(sim.deflect(2,alert.id,alert.key) and !sim.deflect(2,alert.id,alert.key),"one-shot response")
		for i in 55:advance()
		check(!sim.warning(target) and target.hp==100 and absf(sim.balls[alert.id][0].x)>8.,"deflected shot cannot reacquire")
	sim.balls.clear()
	# Launch against a stationary target, then repeat with a sudden sidestep.
	source.stock[9]=3
	source.cool=0.
	target.spawn(Vector3(0,0,-28),0)
	target.effects.times.clear()
	sim.launch(source)
	var straight=sim.balls[sim.serial]
	check(is_equal_approx(straight[1].length(),24.),"muzzle velocity")
	var warning_ticks=0
	for tick in 150:
		advance()
		if sim.warning(target):warning_ticks+=1
		if sim.balls.is_empty():break
	print("METRIC warning ",warning_ticks/60.," s")
	check(target.hp==78 and warning_ticks>=72,"straight shot and extended reaction window")
	target.spawn(Vector3(0,0,-15),0)
	target.effects.times.clear()
	source.cool=0.
	sim.launch(source)
	var turning=sim.balls[sim.serial]
	for tick in 31:advance()
	var before=turning[1]
	for tick in 30:
		target.position.x+=.22
		advance()
		if tick==0:
			var error=before.angle_to(sim.chest(target)-turning[0])
			check(before.angle_to(turning[1])<error*.5,"inertia limits first correction")
	print("turn ",turning," pos ",target.position," hp ",target.hp)
	print("METRIC after turn ",turning[1].length()," m/s")
	check(turning[1].length()<16. and turning[1].length()>=9. and target.hp==100 and turning[11]==null,"sharp dodge bleeds speed and breaks lock")
	sim.balls.clear()
	target.spawn(Vector3(0,0,-2),0)
	seed(9817)
	var dives=0
	for i in 200:
		source.stock[9]=3
		source.cool=0.
		sim.launch(source)
		var launched=sim.balls[sim.serial]
		if launched[1].y< -20. and !launched[11]:dives+=1
		sim.balls.clear()
	print("METRIC dives at two metres ",dives,"/200")
	check(dives>40 and dives<100 and sim.dive_chance(7.)==0. and sim.dive_chance(4.)<sim.dive_chance(2.),"close launch risk fades with range")
	target.spawn(Vector3(0,0,-15),0)
	target.effects.times.clear()
	var wall=StaticBody3D.new()
	var shape=CollisionShape3D.new()
	shape.shape=BoxShape3D.new()
	shape.shape.size=Vector3(5,5,1)
	wall.add_child(shape)
	wall.position=Vector3(0,1,-7)
	root.add_child(wall)
	await physics_frame
	await physics_frame
	source.stock[9]=3
	source.cool=0.
	sim.launch(source)
	advance()
	check(!sim.warning(target),"cover blocks lock")
	for i in 60:advance()
	check(sim.balls.is_empty() and target.hp==100,"cover stops shot")
	quit(fails)
