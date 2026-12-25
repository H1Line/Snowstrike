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
	print("FAILURES ",fails)
	quit(fails)