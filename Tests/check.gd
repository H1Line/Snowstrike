extends SceneTree
var count=0
var bad=0
func check(ok,label):
	count+=1
	if !ok:
		bad+=1
	print("PASS " if ok else "FAIL ",label)
func _initialize():
	run.call_deferred()
func run():
	var floor_body=StaticBody3D.new()
	var shape=CollisionShape3D.new()
	shape.shape=BoxShape3D.new()
	shape.shape.size=Vector3(200,2,200)
	floor_body.add_child(shape)
	floor_body.position.y=-1
	root.add_child(floor_body)
	var p=preload("res://Player/player.tscn").instantiate()
	root.add_child(p)
	await physics_frame
	await physics_frame
	for i in 45:
		p.motion.tick(p,[i,Vector2.UP,0.0,0.0,2],1.0)
	check(is_equal_approx(-p.velocity.z,p.motion.cfg.sprint) and p.is_on_floor(),"sprint")
	p.motion.tick(p,[46,Vector2.UP,0.0,0.0,6],1)
	check(p.motion.slide>0 and p.velocity.z < -10.5,"slide")
	p.motion.tick(p,[47,Vector2.UP,0.0,0.0,7],1)
	check(p.velocity.y>8 and p.velocity.z < -11.2,"slide hop")
	p.motion.tick(p,[48,Vector2.RIGHT,0.0,0.0,8],1)
	check(!p.motion.air_dash and p.velocity.x>8,"dash")
	for i in 120:
		p.motion.tick(p,[i,Vector2.UP,0.0,0.0,1],1)
	check(p.velocity.length()<21 and p.position.y>0.1,"bounded bunny hop")
	var sim=preload("res://Snowballs/simulation.gd").new()
	p.spawn(Vector3.ZERO,0)
	p.team=1
	p.uid=3
	p.effects.times.clear()
	sim.hit.connect(func(target,power,_owner,_headshot):target.hp-=power)
	for i in p.C.items.size():
		if i in p.C.GADGETS:p.charges=p.C.LIMIT[i]
		p.slot=i
		p.cool=0
		var before=p.available()
		check(sim.launch(p) and !sim.launch(p) and p.available()==before-int(i not in p.C.PODS),p.C.items[i].title)
	for ticks in [1,27,48,90]:
		p.reset_kit()
		p.spawn(Vector3.ZERO,0)
		sim.balls.clear()
		for i in ticks:p.throw_tick(16,sim)
		check(sim.balls.is_empty() and p.pack()[22]==mini(48,ticks),"hold and sync "+str(ticks))
		for i in 8:p.throw_tick(0,sim)
		var expected={1:18,27:27,48:36,90:36}
		check(sim.balls.size()==1 and sim.balls.values()[0][8]==expected[ticks] and is_inf(p.available()),"released "+str(ticks))
	p.reset_kit()
	p.spawn(Vector3.ZERO,0)
	for i in 22:p.throw_tick(16,sim)
	p.throw_tick(128,sim)
	p.throw_tick(0,sim)
	check(p.wind_ticks==0 and is_inf(p.available()),"cancel while in menu")
	p.effects.times.clear()
	sim.affect(p,1,10,2,0)
	check(p.hp==88,"ice damage")
	sim.affect(p,2,15,4,1)
	check(p.hp==88 and p.recovery_left==180,"heal starts without a burst")
	for i in 180:p.equip([i,Vector2.ZERO,0.,0.,0,7,0])
	check(p.hp==100 and !p.recovery_left,"complete healing")
	for k in [3,4,4]:
		sim.affect(p,k,5,2,0)
	check(p.effects.times.cold==4.0,"cold cap")
	var harm=0
	for i in 260:
		harm+=p.effects.step(1.0/60)
	check(harm==12 and p.effects.times.is_empty(),"lemon and expiry")
	print("RESULT ",count-bad,"/",count)
	quit(bad)
