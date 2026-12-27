extends SceneTree
var fails=0
var arena
var p
var sim
var players={}
var space
var last_contact
func check(ok,label):
	if !ok:fails+=1
	print("PASS " if ok else "FAIL ",label)
func _initialize():
	run.call_deferred()
func move(frames,flags,dir=Vector2.UP):
	for i in frames:
		p.motion.tick(p,[i,dir,0.0,0.0,flags],1.0)
		await physics_frame
func launch(kind,slot=0):
	p.slot=slot
	p.kind=kind
	p.bag[kind]=12
	p.cool=0
	var prediction
	last_contact=null
	if slot==7:
		var stock=p.stock[slot]
		prediction=sim.preview(p,space)
		check(sim.balls.is_empty() and stock==p.stock[slot] and last_contact==null,"preview does not fire")
	sim.launch(p)
	for i in 45:
		sim.step(1.0/60,space,players)
		await physics_frame
	if slot==7:
		check(last_contact!=null and last_contact.distance_to(prediction.point)<.001,"guide matches impact kind "+str(kind))
func run():
	arena=preload("res://Maps/arena.gd").new()
	root.add_child(arena)
	arena.box(Vector3(0,-1,0),Vector3(80,2,80))
	arena.box(Vector3(0,2,-4),Vector3(6,4,.5))
	arena.box(Vector3(8,.19,-3),Vector3(4,.38,2))
	arena.box(Vector3(14,.05,0),Vector3(4,.1,18)).add_to_group("ice")
	arena.ramp(-10,0,5,4,13,1)
	arena.box(Vector3(-20,1,-2),Vector3(3,2,.75)).add_to_group("soft")
	p=preload("res://Player/player.tscn").instantiate()
	root.add_child(p)
	p.spawn(Vector3.ZERO,0)
	space=p.get_world_3d().direct_space_state
	await physics_frame
	await move(15,2)
	await move(1,3)
	await move(20,2)
	check(p.is_on_wall(),"wall contact")
	await move(1,1)
	check(p.velocity.z>7 and p.velocity.y>7,"rebound")
	p.spawn(Vector3(0,0,-3.39),0)
	await move(16,2,Vector2(.6,-.8))
	check(p.position.x>.62 and p.velocity.x>3.,"slide along wall without stopping")
	p.spawn(Vector3(4,.16,0),0)
	p.velocity.y=-3.
	await move(1,1)
	var before=p.motion.pack()
	p.motion.restore(before)
	await move(4,0)
	check(p.velocity.y>6.,"buffered jump survives release and reconciliation")
	p.spawn(Vector3(8,0,0),0)
	await move(36,0)
	check(p.position.y>.32 and p.position.z< -2,"step up "+str(p.position))
	await move(1,4)
	check(p.motion.duck and p.get_node("Hull").shape.height<1.2,"crouch")
	await move(1,0)
	check(!p.motion.duck,"stand up")
	p.spawn(Vector3(14,.1,5),0)
	await move(30,2)
	await move(20,0,Vector2.ZERO)
	check(p.motion.ice and p.velocity.z< -6.5,"ice coast")
	p.spawn(Vector3(-10,3.8,-5.3),0)
	await move(19,2,Vector2.DOWN)
	await move(1,6,Vector2.DOWN)
	var v=p.velocity.z
	await move(13,6,Vector2.DOWN)
	check(p.motion.slide>0 and p.velocity.z>v,"accelerate down slope %.2f -> %.2f"%[v,p.velocity.z])
	p.uid=1
	p.team=0
	p.spawn(Vector3(-20,.02,0),0)
	var other=preload("res://Player/player.tscn").instantiate()
	root.add_child(other)
	other.uid=2
	other.team=1
	other.spawn(Vector3(-20,.02,-4),0)
	other.effects.times.clear()
	players={1:p,2:other}
	sim=preload("res://Snowballs/simulation.gd").new()
	sim.impact.connect(func(pos,_kind,_surface):last_contact=pos)
	sim.hit.connect(func(target,amount,_id,_headshot):target.hp-=amount)
	await physics_frame
	await launch(0,7)
	check(other.hp==100 and sim.balls.is_empty(),"cover blocks white")
	await launch(1,7)
	check(other.hp<100,"ice crosses snow")
	await launch(p.C.SMOKE,7)
	check(sim.clouds.size()==1,"smoke grenade cloud")
	for i in 210:sim.step(1.0/60,space,players)
	check(sim.clouds.is_empty(),"cloud expires")
	p.kind=0
	p.slot=0
	p.stock[0]=1
	p.bag[0]=25
	p.equip([1,Vector2.ZERO,0,0,32,0,0])
	check(p.refill>0 and p.refill<1.2,"reload duration")
	for i in 80:p.equip([2,Vector2.ZERO,0,0,0,0,0])
	check(p.stock[0]==20 and p.refill==0,"refill")
	p.spawn(Vector3(-20,.02,-2.8),0)
	other.team=0
	p.pitch=-.11
	await physics_frame
	await launch(0,7)
	check(absf(last_contact.y)<.001 and last_contact.z< -5,"guide skips ally and reaches floor")
	await launch(2,7)
	check(last_contact.z> -4,"healing snow stops on ally")
	p.pitch=1.2
	check(sim.preview(p,space).normal==Vector3.ZERO,"no false marker in sky")
	p.spawn(Vector3(0,20,0),0)
	p.kind=0
	p.throw_tick(16,sim)
	p.yaw=PI/2
	p.velocity=Vector3(0,0,8)
	p.throw_tick(0,sim)
	check(sim.balls.size()==1,"release fires on first tick")
	p.yaw=0.
	p.velocity=Vector3.ZERO
	var speed=p.C.items[7].speed
	check(sim.balls[sim.serial][1].is_equal_approx(Vector3(-speed,0,1.6)),"release aim and inherited lateral speed stay fixed")
	p.cool=0.
	p.ping=400
	for i in p.WIND_MAX:p.throw_tick(16,sim)
	p.throw_tick(0,sim)
	check(sim.balls[sim.serial][8]==36 and sim.balls[sim.serial][9]==5,"full charge and capped latency compensation")
	var full=sim.balls[sim.serial]
	sim.step(sim.tick_time,space,players)
	check(is_equal_approx(full[0].z,-speed*6./60.),"projectile catches up by at most five extra ticks")
	sim.step(sim.tick_time,space,players)
	check(is_equal_approx(full[0].z,-speed*7./60.),"catch-up runs once")
	other.team=1
	var origin=Vector3(0,21,0)
	var end=origin+Vector3.FORWARD
	other.spawn(Vector3(.5,20,-.5),0)
	other.history=[[Vector3(-.5,20,-.5),1.8],[other.position,1.8]]
	var ignore=[p.get_rid()]
	check(sim.contact(space,origin,end,ignore,0,0,[other],0,true).get("collider")==other,"crossing between ticks")
	check(sim.contact(space,origin,end,ignore,0,0,[other]).is_empty(),"near miss stays a miss")
	other.position.x=.43
	check(sim.contact(space,origin,end,ignore,0,0,[other]).get("collider")==other,"edge of snowball hits")
	other.spawn(Vector3(4,20,-.5),0)
	check(other.history.is_empty(),"respawn clears hit history")
	sim.balls.clear()
	p.spawn(Vector3(-20,.02,0),0)
	other.spawn(Vector3(-20,.02,-3),0)
	other.effects.times.clear()
	p.throw_tick(16|p.TAP,sim)
	sim.step(sim.tick_time,space,players)
	check(other.hp==100 and sim.balls.is_empty(),"catch-up respects cover")
	p.cool=0.
	p.kind=1
	p.bag[1]=1
	p.throw_tick(16|p.TAP,sim)
	sim.step(sim.tick_time,space,players)
	check(other.hp==78 and p.bag[1]==0 and sim.balls.is_empty(),"catch-up hits once through soft cover with ice")
	# 200 ms RTT and three interpolation ticks. The target crossed the
	# reticle 15 ticks ago and is now well clear of the line of fire.
	p.reset_kit()
	p.spawn(Vector3(0,20,0),0.)
	p.ping=200
	p.view_age=15
	other.spawn(Vector3(1.5,20,-1.7),0.)
	other.effects.times.clear()
	for i in 15:other.history.append([Vector3(i*.1,20,-1.7),1.8])
	p.slot=0
	sim.launch(p)
	sim.step(sim.tick_time,space,players)
	check(other.hp==84 and sim.balls.is_empty(),"delayed shot hits the displayed moving target once")
	p.slot=p.C.ICICLE
	p.cool=0.
	p.view_age=16
	sim.launch(p)
	check(other.hp==49,"knife uses the same delayed target history")
	print("FAILURES ",fails)
	quit(fails)
