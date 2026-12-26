extends SceneTree
var fails=0
var p
func _initialize():run.call_deferred()
func move(n,keys=2,dir=Vector2.UP):
	for i in n:
		p.motion.tick(p,[i,dir,0.,0.,keys],1.)
		await physics_frame
func check(ok,label):
	if !ok:fails+=1
	print("PASS " if ok else "FAIL ",label)
func run():
	var a=preload("res://Maps/arena.gd").new()
	root.add_child(a)
	p=preload("res://Player/player.tscn").instantiate()
	root.add_child(p)
	var i=0
	for terrain in ["snow","packed","asphalt","ice"]:
		var x=i*6
		i+=1
		a.box(Vector3(x,-1,0),Vector3(5,2,70)).add_to_group(terrain)
		p.spawn(Vector3(x,.01,8),0)
		await physics_frame
		await move(40)
		var init=-p.velocity.z
		var at=p.position.z
		await move(12,0,Vector2.ZERO)
		var dist=at-p.position.z
		print("METRIC ",terrain," sprint %.2f coast %.3f speed %.3f"%[init,dist,-p.velocity.z])
		check(init>6 and init<8,"sprint")
		if terrain=="ice":check(-p.velocity.z>init*.9 and dist>1.1,"ice retains speed")
		else:check(dist<.18 and absf(p.velocity.z)<.01,"brake "+terrain)
	a.box(Vector3(25,-1,0),Vector3(5,2,40))
	for delay in [1,45,90,91]:
		p.spawn(Vector3(25,.01,14),0)
		await move(30)
		await move(delay-1,0)
		var snapshot=p.motion.pack()
		p.motion=p.motion.get_script().new()
		p.motion.restore(snapshot)
		await move(1,4)
		check((p.motion.slide>0)==(delay<=90),"sprint release to slide at tick "+str(delay))
		if delay<=90:check(-p.velocity.z>10.,"slide retains sprint speed")
	p.spawn(Vector3(25,.01,14),0)
	await move(28)
	await move(15,0,Vector2.ZERO)
	await move(1,4,Vector2.ZERO)
	check(p.motion.slide==0,"stationary crouch after sprint")
	a.box(Vector3(25,.01,5),Vector3(5,.06,10)).add_to_group("ice")
	p.spawn(Vector3(25,.05,4),0)
	await physics_frame
	await move(42)
	await move(6,0,Vector2.ZERO)
	check(!p.motion.ice and absf(p.velocity.z)<.01,"ice edge to snow")
	await move(35,0)
	check(-p.velocity.z<5 and -p.velocity.z>3.5,"walk")
	await move(1,4)
	check(p.motion.slide==0,"no slide at walk")
	a.box(Vector3(60,-1,0),Vector3(50,2,70))
	p.spawn(Vector3(60,.01,12),0)
	await move(30)
	await move(1,6)
	await move(1,3)
	var carry=-p.velocity.z
	await move(22,3,Vector2.RIGHT)
	check(absf(p.velocity.z)<.7 and p.velocity.x>=carry-.05,"turn slide hop without lateral drift or speed loss")
	await move(38,3)
	check(absf(p.velocity.x)<.1 and -p.velocity.z>=carry-.05 and !p.motion.grounded,"next hop follows forward input")
	var coast=p.velocity.z
	await move(10,1,Vector2.ZERO)
	check(is_equal_approx(p.velocity.z,coast),"no steering without input")
	for dash in [false,true]:
		p.spawn(Vector3(60,.01,25),0)
		await move(30)
		await move(48,3)
		await move(1,11 if dash else 3)
		await move(20,3)
		var snapshot=p.motion.pack()
		p.motion=p.motion.get_script().new()
		p.motion.restore(snapshot)
		await move(30,7)
		check(p.motion.grounded and p.motion.slide>0 and -p.velocity.z>10.,"land in slide while holding jump, dash="+str(dash))
		await move(1,6)
		await move(1,15)
		check(p.motion.jumped and (p.motion.dash_ticks>0)==(!dash),"jump out of slide respects dash cooldown")
		if dash:
			await move(21,3)
			await move(1,11)
			check(p.motion.dash_ticks==0 and p.motion.dash_cooldown==1,"dash blocked at tick 74")
			await move(1,3)
			await move(1,11)
			check(p.motion.dash_ticks>0,"dash ready after 1.25s")
			await move(1,4096)
			await move(1,4096|8)
			check(p.motion.dash_ticks==10,"legacy hop flag cannot bypass cooldown")
			await move(1,0)
			await move(1,8)
			check(p.motion.dash_ticks==8,"another press respects cooldown")
	a.box(Vector3(110,-1,0),Vector3(15,2,160))
	p.spawn(Vector3(110,.01,65),0)
	await move(30)
	var peak=0.
	var hops=0
	for tick in 240:
		await move(1,7 if tick%4<2 else 2)
		peak=maxf(peak,-p.velocity.z)
		if p.motion.jumped:hops+=1
	check(hops>=4 and peak<=11.67,"Ctrl+Space spam preserves hops without stacking slide boosts")
	print("FAILURES ",fails)
	quit(fails)
