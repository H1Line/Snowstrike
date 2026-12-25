extends SceneTree
var fails=0
func expect(ok,name):
	if !ok:fails+=1
	print("PASS " if ok else "FAIL ",name)
func _initialize():
	run.call_deferred()

func run():
	var g=preload("res://MatchManager/match.gd").new()
	root.add_child(g)
	g.host(28998,false)
	g.joined(2,"Лис",1)
	g.joined(3,"Снег",0)
	var a=g.players[1]
	var b=g.players[2]
	var c=g.players[3]
	var r=g.rules
	var net=g.net
	expect(!net.valid([1,Vector2(3,0),0.0,0.0,16,2,0],0,8) and !net.valid([1,Vector2.ZERO,NAN,0.0,16,2,0],0,8) and !net.valid([1,Vector2.ZERO,0.0,0.0,16,8,0],0,8),"reject malformed clients")
	expect(a.owned==[7] and a.slot==7 and a.kind==0,"start with ordinary snow")
	a.equip([1,Vector2.ZERO,0,0,0,1,0],-1)
	expect(a.slot==7,"no equip without ownership")
	a.equip([2,Vector2.ZERO,0,0,0,7,1],-1)
	expect(a.kind==0,"no pile no change")
	a.reset_kit()
	g.spawn(a)
	g.damage(b,105,1)
	expect(r.scores==[1,0] and b.wait>0 and b.hp==0,"team score")
	r.reset(1)
	g.spawn(b)
	a.position=r.bases[1]
	r.step(.02,g.players)
	expect(r.flags[1]==1,"steal")
	a.position=r.bases[0]
	r.step(.02,g.players)
	expect(r.scores[0]==1 and r.flags[1]==0,"capture")
	r.reset(2)
	g.damage(a,105,2)
	c.position=a.position
	c.cmd[4]=64
	for j in 94:r.step(1.0/60,g.players)
	expect(a.hp==100,"thaw")
	g.damage(b,105,1)
	r.step(.02,g.players)
	expect(r.winner==0,"freeze win")
	r.reset(4)
	g.spawn(b)
	g.spawn(a)
	r.prep=0
	g.damage(b,150,1)
	r.step(.02,g.players)
	expect(r.inter>0 and r.scores[0]==1,"league elimination")
	r.step(3.2,g.players)
	expect(r.round_no==2 and b.hp==100 and r.prep==5.,"new round with five second preparation")
	g.drop(2)
	g.drop(3)
	g.bot_count=9
	for map in 4:
		g.load_map(map)
		g.chosen_mode=0
		g.start()
		expect(g.players.values().all(func(h):return h.slot==7 and h.owned==[7] and h.kind==0),"restart inventory map "+str(map))
		await physics_frame
		var available=true
		for index in g.arena.drifts.size():
			var d=g.arena.drifts[index]
			var q=PhysicsRayQueryParameters3D.create(d+Vector3.UP*2,d-Vector3.UP*.15,1)
			var floor_hit=g.get_world_3d().direct_space_state.intersect_ray(q)
			if floor_hit.is_empty() or absf(floor_hit.position.y-d.y)>.18 or g.arena.drift_at(d)!=index:
				print("BAD PILE ",d," ",floor_hit)
				available=false
		expect(available and g.arena.drifts.size()>=6,"reachable drifts map "+str(map))
		var origin=g.players[-1].position
		var travelled=0.0
		for n in 615:
			await physics_frame
			travelled=maxf(travelled,origin.distance_to(g.players[-1].position))
		var shots=0
		for p in g.players.values():shots+=p.shots
		expect(g.players.values().all(func(h):return h.owned.size()<=3),"two gear slots")
		expect(shots>20 and travelled>4.0 and g.players.size()==10,"map %d, 9 bots, %d uses, score %s"%[map,shots,str(r.scores)])
	g.leave()
	expect(g.players.is_empty() and g.phase=="menu","return")
	g.dedicated=true
	g.bot_count=3
	g.net.local=0
	g.change("lobby")
	g.joined(5,"Гость",0)
	expect(g.serial==1 and g.players.size()==4 and g.phase=="play","one start on dedicated with bots")
	g.drop(5)
	expect(g.phase=="lobby" and g.players.size()==0,"empty dedicated waits")
	print("FAILURES ",fails)
	quit(fails)
