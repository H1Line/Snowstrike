extends SceneTree
var fails=0
func check(ok,label):
	if !ok:fails+=1
	print("PASS " if ok else "FAIL ",label)
func _initialize():run.call_deferred()
func run():
	var sim=preload("res://Snowballs/simulation.gd").new()
	var p=preload("res://Player/player.tscn").instantiate()
	var target=preload("res://Player/player.tscn").instantiate()
	root.add_child(p)
	root.add_child(target)
	sim.hit.connect(func(v,n,_id,_headshot):v.hp-=n)
	for k in 5:
		p.reset_kit()
		p.kind=k
		p.spawn(Vector3.ZERO,0)
		p.bag[k]=1
		target.spawn(Vector3.FORWARD*4,0)
		target.effects.times.clear()
		target.team=0 if k==2 else 1
		target.hp=50
		check(sim.launch(p,1.) and (is_inf(p.available()) if k==0 else p.available()==0),"last unit "+str(k))
		var ball=sim.balls.values()[0]
		sim.affect(target,k,ball[8],1,0)
		sim.balls.clear()
		var result=target.hp-50
		print("METRIC ",k," delta=",result," effects=",target.effects.times)
		check(result==[-36,-44,0,-24,-30][k],"full throw "+str(k))
		p.cool=0
		p.equip([1,Vector2.ZERO,0.,0.,0,7,8])
		check(p.kind==0 and p.refill==0,"automatic fallback to basic snow")
		if k==2:
			check(target.recovery_left==180,"ally starts gradual recovery")
			for i in 180:target.recover()
			check(target.hp==100,"ally reaches full health")
			target.hp=50
			target.team=1
			sim.affect(target,k,18,1,0)
			check(target.hp==50 and target.recovery_left==0,"no healing opponent")
		if k==3:check(target.effects.times.has("lemon"),"periodic")
		if k==4:check(target.effects.times.has("cold"),"slow")
	print("FAILURES ",fails)
	quit(fails)
