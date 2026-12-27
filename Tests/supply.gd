extends SceneTree

var fails=0
func _initialize():run.call_deferred()

func check(ok,label):
	if !ok:
		fails+=1
		print("FAIL ",label)

func run():
	var g=preload("res://MatchManager/match.gd").new()
	root.add_child(g)
	g.set_physics_process(false)
	g.chosen_mode=5
	g.host(0,false)
	g.rules.prep=0
	g.joined(-1,"A",0)
	g.joined(-2,"B",1)
	g.joined(-3,"C",0)
	await physics_frame
	await physics_frame
	var level=g.arena.level
	var s=level.supply
	var p=g.players[1]
	var enemy=g.players[-2]
	p.team=0
	enemy.team=1
	p.spawn(Vector3(0,.1,189),0)
	g.supply_requested(1,g.serial,s.BUY,Vector2.ZERO)
	check(!s.orders and s.balance(1)==20,"insufficient onyx")
	g.damage(enemy,30,-1)
	g.damage(enemy,70,1)
	check(s.balance(1)==60 and s.balance(-1)==35,"kill and assist")
	s.destroyed(p,0)
	check(s.balance(1)==60,"no friendly salvage")
	for j in 9:s.destroyed(p,1)
	check(s.balance(1)==90,"salvage cap")
	enemy.spawn(Vector3(0,.1,150),0)
	g.damage(enemy,100,1)
	g.rules.time=1.
	g.supply_requested(1,g.serial,s.BUY,Vector2.ZERO)
	check(s.balance(1)==30 and s.orders.has(1),"purchase")
	var order=s.orders[1]
	g.rules.time=3.
	g.supply_requested(1,g.serial,s.UNPACK,Vector2.ZERO)
	check(order.state==s.FLIGHT,"no early pickup")
	check(order.duration>=15 and order.duration<=35,"flight duration")
	p.position.x=2.
	g.rules.time=40.
	s.step(g)
	check(order.pos.is_equal_approx(p.position),"delivered to moving player")
	p.position.x=20
	g.supply_requested(1,g.serial,s.UNPACK,Vector2.ZERO)
	check(order.state==s.BOX,"no distant pickup")
	p.position.x=0
	g.rules.time=41.
	g.supply_requested(1,g.serial,s.UNPACK,Vector2.ZERO)
	check(order.state==s.BAG,"pickup")
	for id in [-1,-3]:
		s.orders[id]=order.duplicate()
		s.orders[id].state=s.READY
		s.orders[id].pos=Vector3(id*12,0,180)
		g.players[id].team=0
	g.rules.time=42.
	g.supply_requested(1,g.serial,s.PLACE,Vector2.ZERO)
	check(order.state==s.BAG,"two active per team")
	s.orders[-3].state=s.SPENT
	g.rules.time=43.
	g.supply_requested(1,g.serial,s.PLACE,Vector2.ZERO)
	check(order.state==s.READY,"install")
	var target=Vector2(0,195)
	enemy.spawn(Vector3(0,.1,195),0)
	enemy.effects.times.clear()
	g.rules.time=44.
	g.supply_requested(1,g.serial,s.FIRE,Vector2(INF,0))
	g.supply_requested(1,g.serial,s.FIRE,Vector2(211,0))
	check(!s.shots,"invalid target")
	g.rules.time=45.
	g.supply_requested(1,g.serial,s.FIRE,target)
	g.rules.time=49.
	s.step(g)
	check(!enemy.hp and p.hp==100 and order.charges==1,"salvo damage")
	g.rules.time=74.99
	g.supply_requested(1,g.serial,s.FIRE,target)
	check(!s.shots,"cooldown")
	g.rules.time=75.2
	g.supply_requested(1,g.serial,s.FIRE,target)
	check(order.state==s.SPENT and s.active(0)==1,"second salvo frees team slot")
	g.rules.time=110.
	s.step(g)
	s.award(1,100)
	g.supply_requested(1,g.serial,s.BUY,Vector2.ZERO)
	check(order.state==s.SPENT and s.balance(1)==170,"one per match")
	g.respawn_all(true)
	check(!s.orders and !s.wallet and !s.shots,"reset")
	p.heals=2
	s.award(1,180)
	g.supply_requested(1,g.serial,s.BUY_HEAL,Vector2(4,0))
	check(!s.healing,"three per order")
	for j in 3:
		g.rules.time+=1.
		g.supply_requested(1,g.serial,s.BUY_HEAL,Vector2(3,0))
	check(s.flights(1).size()==2 and s.balance(1)==80 and s.heal_limit(p)==2,"two paid drones")
	g.rules.time+=36.
	p.position.x=7
	s.step(g)
	check(!s.flights(1) and s.closest_box(p).pos==p.position,"both delivered")
	for j in 2:
		g.rules.time+=1.
		g.supply_requested(1,g.serial,s.UNPACK,Vector2.ZERO)
	check(p.heals==8 and !s.healing,"unpack both")
	print("Supply failures ",fails)
	quit(fails)
