extends SceneTree
var fails=0
func check(ok,label):
	if !ok:fails+=1
	print("PASS " if ok else "FAIL ",label)
func _initialize():run.call_deferred()
func run():
	var g=preload("res://MatchManager/match.gd").new()
	g.assault_map=preload("res://Level/TechnicalTest.tscn")
	root.add_child(g)
	g.set_physics_process(false)
	g.chosen_mode=3
	g.host(0,false)
	g.joined(2,"B",1)
	g.joined(3,"C",0)
	var a=g.players[1]
	var b=g.players[2]
	var c=g.players[3]
	a.team=0
	b.team=1
	c.team=0
	var r=g.rules
	var s=r.assault
	var level=g.arena.level
	var zone=s.current().zones[1]
	for y in [0.,5.]:
		var extra=zone.get_node("Area").duplicate()
		zone.add_child(extra)
		extra.position.y+=y
	check(level.validate().is_empty(),"valid scene")
	await physics_frame
	await physics_frame
	check(r.prep==5.,"five second preparation")
	for i in 299:r.step(1./60,g.players)
	check(s.phase==s.Phase.PREPARATION,"preparation lasts 299 ticks")
	r.step(1./60,g.players)
	check(s.phase==s.Phase.NORMAL and r.prep==0.,"play on tick 300")
	r.step(90000.,g.players)
	check(r.winner==-1 and s.lives==30 and r.time==0,"no ordinary clock or passive loss")
	a.position=Vector3(0,0,4)
	c.position=a.position+Vector3.UP*5
	b.position=Vector3(7,0,0)
	for tick in 60:r.step(1./60,g.players)
	check(is_equal_approx(s.progress[1],1./16.),"two players take 16 seconds")
	s.clear_progress()
	b.position=a.position
	b.team=0
	for tick in 799:r.step(1./60,g.players)
	check(!s.controlled[1] and is_equal_approx(s.progress[1],799./800.),"three players need 800 ticks")
	s.clear_progress()
	b.team=1
	r.step(3.,g.players)
	check(s.counts[1]==[2,1] and is_equal_approx(s.progress[1],.15),"3D union, majority, no duplicate")
	c.hp=0
	r.step(1.,g.players)
	check(is_equal_approx(s.progress[1],.15),"tie and dead ignored")
	a.position=Vector3(-6,0,0)
	r.step(1.,g.players)
	check(is_equal_approx(s.progress[1],.125),"defense reverses")
	b.position=Vector3(7,0,0)
	r.step(100.,g.players)
	check(is_equal_approx(s.progress[1],.125),"vacant held")
	a.position=Vector3(0,0,4)
	r.step(20.,g.players)
	check(s.progress==[0.,1.] and s.lives==35,"second before first")
	b.position=a.position
	a.position=Vector3(0,0,-4)
	r.step(39.,g.players)
	check(s.controls_sector() and s.hold_paused() and s.hold==0.,"last fraction still owned, defender blocks hold")
	r.step(1.,g.players)
	check(!s.controls_sector() and s.progress==[1.,0.] and s.sector==0,"defenders retake a completed site as the other falls")
	b.position=Vector3(7,0,0)
	a.position=Vector3(0,0,4)
	r.step(20.,g.players)
	check(s.progress==[1.,1.] and s.sector==0 and s.lives==40 and r.scores[0]==2,"both required, no repeat score or lives")
	r.step(3.,g.players)
	b.position=a.position
	r.step(1.,g.players)
	check(s.hold==4. and s.status[1]==s.CONTESTED,"ties keep control and freeze point progress")
	a.position=Vector3(0,0,-4)
	r.step(1.,g.players)
	check(s.hold==4. and s.status[1]==s.REVERSING,"defender majority pauses hold")
	r.step(39.,g.players)
	check(s.hold==0. and !s.controlled[1],"retake cancels hold")
	b.position=Vector3(7,0,0)
	a.position=Vector3(0,0,4)
	r.step(20.,g.players)
	r.step(4.99,g.players)
	check(s.sector==0,"nearly held")
	a.owned=[7,2]
	a.bag[1]=17
	r.step(.01,g.players)
	b.position=Vector3(0,0,4)
	check(s.phase==s.Phase.ADVANCE and level.allowed==[1,0] and !level.gates[0].visible and s.lives==40,"forward gate")
	var at=Vector3(23,0,0)
	a.position=at
	r.step(11.,g.players)
	check(s.sector==1 and level.allowed==[1] and !level.gates[0].visible and a.position==at and level.outside_front(b.position),"stragglers retain exit")
	var prior=b.position
	g.simulate(b)
	check(b.position.distance_to(prior)<.3 and b.hp==90,"outside damage without teleport")
	b.position=at
	g.simulate(b)
	r.step(.02,g.players)
	check(b.outside_ticks==0 and b.hp==90 and level.gates[0].visible,"safe arrival closes gate")
	check(a.owned==[7,2] and a.bag[1]==17,"equipment preserved")
	a.position=Vector3(0,0,4)
	level.restrict(a,at)
	check(a.position==at and level.allowed==[1],"locked sectors")
	c.wait=.001
	g.simulate(c)
	check(s.lives==39 and c.hp==100 and s.spent==1,"actual respawn spends one")
	s.counter=s.counter.duplicate()
	s.counter.chance=0.
	s.progress[0]=.4
	a.hp=0
	s.check_counter(g.players)
	check(!s.wave_checked,"half is not a majority")
	c.hp=0
	s.check_counter(g.players)
	s.counter.chance=1.
	s.check_counter(g.players)
	check(s.wave_checked and s.phase==s.Phase.NORMAL,"one chance per wave")
	c.hp=100
	s.check_counter(g.players)
	c.hp=0
	s.check_counter(g.players)
	check(s.phase==s.Phase.COUNTER and s.progress==[0.,0.] and a.team==0 and b.team==1,"majority event and roles")
	a.hp=100
	c.hp=100
	r.step(91.,g.players)
	check(s.phase==s.Phase.NORMAL and s.progress==[.4,0.] and !s.can_counter(),"failed counter restored, once")
	s.counter.uses=2
	s.start_counter()
	for z in s.current().zones:
		b.position=z.global_position
		r.step(20.,g.players)
	r.step(5.,g.players)
	check(s.phase==s.Phase.RETREAT and s.sector==0 and s.lives==39,"successful counter")
	r.step(11.,g.players)
	check(s.progress==[0.,0.] and s.phase==s.Phase.NORMAL,"reset returned sector")
	for i in 2:s.claim(r,i)
	r.step(5.,g.players)
	check(s.lives==39,"no repeat reward")
	r.step(11.,g.players)
	s.lives=0
	c.hp=0
	c.wait=.001
	g.simulate(c)
	r.step(.1,g.players)
	check(r.winner<0 and c.hp==0,"survive at zero")
	s.claim(r,0)
	g.simulate(c)
	check(s.lives==4 and c.hp==100,"reinforcement resumes")
	s.claim(r,1)
	r.step(1.,g.players)
	check(s.sector==1 and s.progress[1]<1.,"defender still guards second site")
	b.position=Vector3(26,0,0)
	a.position=s.current().zones[1].global_position
	r.step(2.,g.players)
	r.step(5.,g.players)
	r.step(11.,g.players)
	a.position=s.current().zones[0].global_position
	r.step(20.,g.players)
	r.step(5.,g.players)
	check(r.winner==0 and s.lives==9,"final victory without bonus")
	g.start()
	check(s.lives==30 and s.uses==0 and s.paid.is_empty() and s.sector==0 and a.owned==[7,13],"reset")
	r.step(16.,g.players)
	s.lives=0
	for p in g.players.values():
		if p.team==0:p.hp=0
	r.step(.1,g.players)
	check(r.winner==1,"exhaustion victory")
	print("FAILURES ",fails)
	quit(fails)
