extends SceneTree
var fails=0
func check(ok,label):
	if !ok:fails+=1
	print("PASS " if ok else "FAIL ",label)
func _initialize():run.call_deferred()
func run():
	var g=preload("res://MatchManager/match.gd").new()
	root.add_child(g)
	g.set_physics_process(false)
	g.chosen_mode=3
	g.host(0,false)
	g.joined(2,"B",1)
	var a=g.players[1]
	var b=g.players[2]
	var l=g.loot
	await physics_frame
	for i in [0,1,3]:
		a.position=g.arena.drifts[i]
		b.position=a.position
		l.interact(a,false)
		l.interact(b,false)
		for j in 29:
			l.interact(a,true)
			l.interact(b,true)
		check(l.timers[i]==0,"no early claim")
		check(l.interact(a,true) and !l.interact(b,true),"one winner")
		check(l.timers[i]==l.DELAYS[l.types[i]],"restore time")
		if i==3:
			check(l.drops.has(i) and a.owned==[7] and !l.interact(a,true),"separate pickup")
			l.interact(a,false)
			check(l.interact(a,true) and a.owned.size()==2 and !l.drops.has(i),"claim after release")
		l.tick(l.DELAYS[l.types[i]])
		check(l.timers[i]==0,"restored")
	check(a.bag[0]==60 and a.bag.slice(1).max()==12,"snow supplies")
	var rare=a.bag.find(12)
	a.equip([0,Vector2.ZERO,0.,0.,0,7,rare+2])
	check(a.kind==rare and a.available()==12 and a.refill==0,"instant hand selection")
	g.snow.launch(a)
	g.damage(a,100,2)
	g.spawn(a)
	check(a.owned.size()==2 and a.available()==11 and a.bag[rare]==11,"no free refill at respawn")
	a.position=g.arena.drifts[3]
	a.owned=[7,0,1]
	l.drops[3]=3
	l.interact(a,false)
	check(!l.interact(a,true) and a.owned==[7,0,1],"hands cannot be replaced")
	a.slot=1
	a.refill=.5
	check(l.interact(a,true) and l.drops[3]==1 and a.owned==[7,0,3],"swap selected")
	check(a.slot==7 and a.refill==0,"swapping a reloading launcher frees hands")
	g.joined(-1,"Bot",0)
	var bot=g.players[-1]
	bot.position=g.arena.drifts[3]
	bot.owned=[7,0,3]
	bot.slot=3
	check(g.bot_brain.think(bot,g)[6]!=1,"full bot skips swapped item")
	bot.owned=[7,3]
	check(g.bot_brain.think(bot,g)[6]==1,"bot with free slot still collects")
	g.respawn_all()
	check(a.owned==[7] and a.bag==[36,0,0,0,0,0] and l.drops.is_empty(),"round reset")
	for slot in 7:
		a.owned=[7,slot]
		a.slot=slot
		a.stock[slot]=1
		a.bag[0]=4
		a.cool=0.
		var cmd=[0,Vector2.ZERO,0.,0.,16,slot,0]
		a.throw_tick(16,g.snow)
		a.equip(cmd)
		check(a.refill>0 and a.available()==0,"empty magazine starts reload "+str(slot))
		var before=a.shots
		for i in 120:
			if a.refill<=0 and a.cool<=0:break
			a.throw_tick(16,g.snow)
			a.equip(cmd)
		check(a.shots==before and a.available()==3 and a.bag[0]==3,"partial reserve "+str(slot))
		a.throw_tick(16,g.snow)
		check(a.shots==before+1,"held fire resumes "+str(slot))
	a.stock[a.slot]=0
	a.bag[0]=0
	a.bag[4]=6
	a.equip([0,Vector2.ZERO,0.,0.,0,a.slot,0])
	check(a.refill==0 and a.kind==0,"never switches type automatically")
	a.bag[0]=2
	a.equip([0,Vector2.ZERO,0.,0.,0,a.slot,0])
	check(a.refill>0,"new supply restarts empty magazine")
	a.equip([0,Vector2.ZERO,0.,0.,0,a.slot,6])
	check(a.next_kind==4,"radial selection takes priority")
	a.equip([0,Vector2.ZERO,0.,0.,0,7,0])
	check(a.refill==0 and a.kind==0 and a.slot==7 and a.available()==2,"switch cancels refill and uses reserve")
	a.reset_kit()
	g.spawn(a)
	var initial_shots=a.shots
	for attempt in 37:
		for tick in 45:
			var flags=16 if tick<a.WIND_MIN else 0
			a.equip([0,Vector2.ZERO,0.,0.,flags,7,8 if tick==3 else 0])
			a.throw_tick(flags,g.snow)
	check(a.shots==initial_shots+36 and a.available()==0 and a.stock[7]==0,"36 hand throws without reloading, 37th blocked")
	a.bag[0]+=3
	check(a.available()==3 and g.snow.launch(a) and a.available()==2,"new snow immediately usable by hand")
	print("FAILURES ",fails)
	quit(fails)
