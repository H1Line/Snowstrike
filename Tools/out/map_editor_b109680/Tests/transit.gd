extends SceneTree
var fails=0
var p
func check(ok,label):
	if !ok:fails+=1
	print("PASS " if ok else "FAIL ",label)
func _initialize():run.call_deferred()
func move(n,keys=0):
	for j in n:
		p.move_local([0,Vector2.ZERO,0.,0.,keys,7,0])
		await physics_frame
func run():
	var a=preload("res://Maps/arena.gd").new()
	root.add_child(a)
	a.build(4)
	p=preload("res://Player/player.tscn").instantiate()
	root.add_child(p)
	p.set_meta("front",true)
	a.front.unlock(2)
	for line in p.motion.transit.cables:
		for i in 2:
			p.spawn(line[i]+Vector3.UP*.04,0)
			await move(6)
			await move(12,64)
			var m=p.motion.get_script().new()
			m.restore(p.motion.pack())
			check(m.transit.active>=0 and m.transit.target!=i,"sync")
			await move(188,64)
			check(p.motion.grounded and p.position.distance_to(line[1-i])<4.4 and p.motion.transit.active<0,"exit "+str(p.position))
	p.spawn(p.motion.transit.cables[0][0],0)
	await move(5)
	await move(28,64)
	await move(1,1)
	check(p.motion.transit.active<0 and p.velocity.y>7,"jump off")
	a.front.unlock(0)
	for pad in p.motion.transit.pads:
		p.spawn(pad,0)
		await move(39)
		check(p.position.y>3.9,"launch")
		await move(110)
		check(p.motion.grounded,"land")
	p.spawn(Vector3(-21,0,0),0)
	await move(5)
	for i in 48:
		p.move_local([i,Vector2.RIGHT,0.,0.,11,7,0])
		await physics_frame
	check(p.position.x< -19.,"closed gate")
	a.front.unlock(2)
	for runup in [[-57,0,Vector2.RIGHT],[-27,0,Vector2.LEFT],[-11,-6.5,Vector2.RIGHT],[15,6.5,Vector2.LEFT],[39,-18,Vector2.DOWN],[39,22,Vector2.UP]]:
		var start=Vector3(runup[0],.08,runup[1])
		var dir=runup[2]
		p.spawn(start,0)
		await move(6)
		var drift=0.
		for i in 123:
			p.move_local([i,dir,0.,0.,2,7,0])
			await physics_frame
			var displacement=p.position-start
			drift=maxf(drift,absf(Vector2(displacement.x,displacement.z).cross(dir)))
			if p.position.y>3.32 and p.motion.grounded and p.motion.slope.y>.99:break
		check(drift<.04 and p.position.y>3.32,"straight climb "+str(start)+" drift="+str(drift))
	for pad in p.motion.transit.pads:
		p.spawn(pad-Vector3.RIGHT*2.7+Vector3.UP*.1,0)
		await move(5)
		var reached=false
		for i in 95:
			p.move_local([i,Vector2.RIGHT,0.,0.,2,7,0])
			await physics_frame
			if p.motion.grounded and p.position.y>3.2:
				reached=true
				break
		check(reached,"pad to upper deck "+str(p.position))
	for side in [-1,1]:
		p.spawn(Vector3(-65,.02,36*side),0)
		var high=false
		var ice=false
		for i in 1450:
			p.move_local([i,Vector2.RIGHT,0.,0.,2,7,0])
			await physics_frame
			high=high or p.position.y>2.9
			ice=ice or p.motion.ice
			if p.position.x>=66:break
		check(high and ice and p.position.x>=66,"full flank sprint "+str(p.position))
	print("FAILURES ",fails)
	quit(fails)
