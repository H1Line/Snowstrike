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
	b.position=a.position
	c.position=a.position+Vector3.UP*5
	r.step(3.,g.players)
	check(s.counts[1]==[2,1] and is_equal_approx(s.progress[1],.25),"3D union, majority, no duplicate")
	c.hp=0
	r.step(1.,g.players)
	check(s.progress[1]==.25,"tie and dead ignored")
	a.position=Vector3(-6,0,0)
	r.step(1.,g.players)
	check(is_equal_approx(s.progress[1],.18),"defense reverses")
	b.position=Vector3(7,0,0)
	r.step(100.,g.players)
	check(is_equal_approx(s.progress[1],.18),"vacant held")
	a.position=Vector3(0,0,4)
	r.step(20.,g.players)
	check(s.progress==[0.,1.] and s.lives==35,"second before first")
	b.position=a.position
	a.position=Vector3(0,0,-4)
	a.owned=[7,2]
	a.bag[1]=17
	r.step(20.,g.players)
	check(s.phase==s.Phase.ADVANCE and level.allowed==[1,0] and !level.gates[0].visible and s.lives==40,"forward gate")
	var at=Vector3(23,0,0)
	a.position=at
	r.step(11.,g.players)
	check(s.sector==1 and level.allowed==[1] and level.gates[0].visible and a.position==at and level.within(b.position),"only stragglers moved")
	check(a.owned==[7,2] and a.bag[1]==17,"equipment preserved")
	a.position=Vector3(0,0,4)
	level.restrict(a,at)
	check(a.position==at and !g.arena.available_pile(0) and !g.arena.available_pile(2),"locked sectors")
	c.wait=.001
	g.simulate(c)
	check(s.lives==39 and c.hp==100 and s.spent==1,"actual respawn spends one")
	check(!s.search(b),"threshold")
	s.counter=s.counter.duplicate()
	s.counter.chance=0
	s.counter.guarantee=2
	s.counter.spent_fraction=.01
	s.counter.votes=1
	b.position=level.piles[1].global_position
	for j in 2:
		g.loot.reset()
		g.loot.interact(b,false)
		for k in 30:g.loot.interact(b,true)
		check(s.horn==(j==1),"pity after eligible pile "+str(j))
	g.damage(b,200,1)
	check(s.horn,"shared horn persists")
	g.spawn(b)
	s.progress[0]=.4
	s.vote(a)
	check(s.horn,"reject attacker vote")
	s.vote(b)
	check(!s.horn and s.phase==s.Phase.COUNTER and s.progress==[0.,0.] and a.team==0 and b.team==1,"vote and roles")
	r.step(91.,g.players)
	check(s.phase==s.Phase.NORMAL and s.progress==[.4,0.] and !s.can_counter(),"failed counter restored, once")
	s.counter.uses=2
	s.start_counter()
	for z in s.current().zones:
		b.position=z.global_position
		r.step(14.,g.players)
	check(s.phase==s.Phase.RETREAT and s.sector==0 and s.lives==39,"successful counter")
	r.step(11.,g.players)
	check(s.progress==[0.,0.] and s.phase==s.Phase.NORMAL,"reset returned sector")
	for i in 2:s.claim(r,i)
	r.step(.1,g.players)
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
	r.step(.1,g.players)
	r.step(11.,g.players)
	a.position=s.current().zones[0].global_position
	r.step(15.,g.players)
	check(r.winner==0 and s.lives==9,"final victory without bonus")
	g.start()
	check(s.lives==30 and s.uses==0 and s.paid.is_empty() and !s.horn and s.sector==0 and a.owned==[7],"reset")
	r.step(16.,g.players)
	s.lives=0
	for p in g.players.values():
		if p.team==0:p.hp=0
	r.step(.1,g.players)
	check(r.winner==1,"exhaustion victory")
	print("FAILURES ",fails)
	quit(fails)
