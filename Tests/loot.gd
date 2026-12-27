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
	await physics_frame
	await physics_frame
	var level=g.arena.level
	var loot=level.loot
	var p=g.players[1]
	var enemy=g.players[-2]
	var rival=g.players[-1]
	var at=Vector3(0,.1,186)
	enemy.configure([[8,2,11],[]])
	for i in g.rules.RESPAWNS:
		enemy.spawn(at,0)
		g.damage(enemy,100,1)
		check(loot.items.is_empty(),"no guns before elimination")
	enemy.spawn(at,0)
	enemy.stock[8]=2
	g.damage(enemy,100,1)
	check(loot.items.size()==2,"only primary and secondary")
	for j in 90:loot.step(j)
	p.configure([[1,11],[]])
	p.spawn(at+Vector3.BACK*12,0)
	p.switch_to(1)
	p.stock[1]=7
	loot.take(p,1)
	check(loot.items.has(1),"no distant pickup")
	p.position=at+Vector3.BACK*3
	rival.spawn(p.position,0)
	var key=loot.aimed(p,-.44,-.34)
	check(key==1,"aim at Polar")
	g.supply_requested(1,g.serial,level.supply.PICKUP,Vector2(key,0))
	g.supply_requested(-1,g.serial,level.supply.PICKUP,Vector2(key,0))
	check(p.slot==8 and p.stock[8]==2 and 11 in p.owned and 1 not in p.owned,"swap and retain ammunition")
	check(8 not in rival.owned and !loot.items.has(key),"no duplicate")
	check(loot.items[3][0]==1 and loot.items[3][1]==7,"old weapon dropped")
	loot.take(p,2)
	check(2 in p.owned and loot.items.size()==1,"empty slot")
	p.spawn(at,0)
	check(8 in p.owned,"survives respawn")
	g.respawn_all(true)
	check(loot.items.is_empty() and 1 in p.owned and 8 not in p.owned,"original loadout next match")
	print("Loot failures ",fails)
	quit(fails)
