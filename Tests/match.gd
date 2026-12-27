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
	g.rules.prep=0
	g.joined(2,"Лис",1)
	g.joined(3,"Снег",0)
	var a=g.players[1]
	var b=g.players[2]
	var c=g.players[3]
	var r=g.rules
	var net=g.net
	var inputs=[]
	for i in range(1,6):inputs.append([i,Vector2.UP,.125,-.2,16,7,0,20+i])
	var wire=net.pack_inputs(inputs)
	expect(net.unpack_inputs(wire,0)==inputs.slice(1) and net.unpack_inputs(wire,4)==[inputs.back()],"recover missed commands without replaying duplicates")
	g.sync_clock(100,true)
	for i in 6:
		var before=g.render_tick
		g.advance_clock(1./60)
		expect(g.render_tick>before,"playback continues through a packet gap")
	g.last_packet=-1
	g.arrival_tick=-1
	# A burst may include moving the camera after releasing the throw.
	for i in range(1,12):
		g.accept(2,[[i,Vector2.ZERO,i*.1,0.,16 if i<5 else 0,7,0]])
	expect(b.queue.size()==3 and b.queue[0][0]==4 and b.queue[1][0]==5 and b.queue[2][0]==11,"retain release aim and latest movement")
	b.queue.clear()
	g.accept(2,[[12,Vector2.ZERO,0.,0.,16|b.TAP,7,0]])
	g.simulate(b)
	g.simulate(b)
	expect(b.shots==1 and b.wind_ticks==0,"single tap with missing next packet")
	g.snow.balls.clear()
	expect(!net.valid([1,Vector2(3,0),0.0,0.0,16,2,0],0,8) and !net.valid([1,Vector2.ZERO,NAN,0.0,16,2,0],0,8) and !net.valid([1,Vector2.ZERO,0.0,0.0,16,8,0],0,8),"reject malformed clients")
	expect(a.owned==[7,13] and a.slot==7 and a.kind==0,"start with ordinary snow")
	a.equip([1,Vector2.ZERO,0,0,0,1,0])
	expect(a.slot==7,"no equip without ownership")
	a.equip([2,Vector2.ZERO,0,0,0,7,1])
	expect(a.kind==0,"unused action leaves basic snow equipped")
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
		expect(g.players[1].owned==[7,13] and g.players[-1].owned==[7,1,0,13] and g.players[-2].owned==[7,3,2,13],"distinct bot kits on map "+str(map))
		await physics_frame
		var origin=g.players[-1].position
		var travelled=0.0
		for n in 615:
			await physics_frame
			travelled=maxf(travelled,origin.distance_to(g.players[-1].position))
		var shots=0
		for p in g.players.values():shots+=p.shots
		expect(g.players.values().all(func(h):return h.owned.size()<=4),"two gear slots")
		expect(shots>20 and travelled>4.0 and g.players.size()==10,"map %d, 9 bots, %d uses, score %s"%[map,shots,str(r.scores)])
	g.leave()
	expect(g.players.is_empty() and g.phase=="menu","return")
	g.dedicated=true
	g.bot_count=3
	g.net.local=0
	g.chosen_mode=3
	g.load_map(4)
	g.warmup()
	g.joined(5,"Гость",0)
	expect(g.serial==0 and g.players.size()==1 and g.phase=="lobby","no start on first join")
	g.joined(6,"Хост",1)
	g.leader=6
	g.start_requested(5,0)
	g.start_requested(6,1)
	expect(g.phase=="lobby","only host can start the current match")
	var guest=g.players[5]
	var reserve=r.assault.lives
	g.damage(guest,120,6)
	for i in 125:await physics_frame
	expect(guest.hp==100 and r.assault.lives==reserve and guest.deaths==0 and g.players[6].kills==0,"warmup respawn without scoring")
	guest.position=r.point()
	for i in 190:await physics_frame
	expect(r.assault.progress.max()==0. and r.prep==0. and r.assault.phase==r.assault.Phase.WAITING,"no capture or countdown")
	guest.bag[4]=2
	guest.owned.append(1)
	g.start_requested(6,0)
	g.start_requested(6,0)
	expect(g.serial==1 and g.players.size()==5 and g.phase=="play" and r.prep==5.,"one host start with bots")
	expect(guest.owned==[7,13] and is_inf(guest.available()) and guest.bag[4]==0,"fresh kit and supplies")
	g.drop(6)
	g.drop(5)
	expect(g.phase=="lobby" and g.players.size()==0,"empty dedicated waits")
	print("FAILURES ",fails)
	quit(fails)
