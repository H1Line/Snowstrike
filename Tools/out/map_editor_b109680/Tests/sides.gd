extends SceneTree
func _initialize():run.call_deferred()

func run():
	seed(19898)
	var g=preload("res://MatchManager/match.gd").new()
	root.add_child(g)
	g.set_physics_process(false)
	g.net.team=1
	g.chosen_mode=3
	g.bot_count=9
	g.host(0,false)
	var counts=[0,0]
	var balanced=true
	var stable=true
	for i in 40:
		if i>0:g.start()
		var side=g.players[1].team
		counts[side]+=1
		g.spawn(g.players[1])
		stable=stable and g.players[1].team==side
		balanced=balanced and g.players.size()==10 and g.players.values().filter(func(p):return p.team==0).size()==5
	var original=g.players[1].team
	for id in range(2,11):
		g.joined(id,"Player",1)
		stable=stable and g.players[1].team==original
		var humans=[0,0]
		for p in g.players.values():
			if p.uid>0:humans[p.team]+=1
		balanced=balanced and absi(humans[0]-humans[1])<=1
	var on_attack={}
	for n in 30:
		g.start()
		var red=0
		for p in g.players.values():
			if p.team==0:
				red+=1
				on_attack[p.uid]=on_attack.get(p.uid,0)+1
		balanced=balanced and red==5
	var ok=counts.min()>0 and on_attack.size()==10 and on_attack.values().max()<30 and stable and balanced
	print("SOLO attack/defense ",counts," MULTI attack counts ",on_attack)
	print("PASS " if ok else "FAIL ","balanced random teams, stable on respawn and late joins")
	quit(0 if ok else 1)
