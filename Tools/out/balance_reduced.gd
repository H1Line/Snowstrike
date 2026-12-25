extends SceneTree
func _initialize():run.call_deferred()
func run():
	var g=preload("res://MatchManager/match.gd").new()
	g.assault_map=preload("res://Maps/Neighbourhood.tscn")
	root.add_child(g)
	g.chosen_mode=3
	g.dedicated=true
	g.net.local=0
	g.bot_count=10
	g.host(0,false)
	var s=g.rules.assault
	for k in 3:
		seed(1998+k)
		g.start()
		for i in 54000:
			await physics_frame
			if i%3600==0 or g.rules.winner>=0:
				var deaths=[0,0]
				for p in g.players.values():deaths[p.team]+=p.deaths
				print(k," time ",i/60," sector ",s.sector," reserve ",s.lives," losses ",deaths," winner ",g.rules.winner)
			if g.rules.winner>=0:break
	quit()