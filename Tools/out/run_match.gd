extends SceneTree
func _initialize():run.call_deferred()
func run():
	seed(1998)
	var g=load("res://MatchManager/match.gd").new()
	g.assault_map=load("res://Maps/Neighbourhood.tscn")
	root.add_child(g)
	g.chosen_mode=3
	g.dedicated=true
	g.net.local=0
	g.bot_count=10
	g.host(0,false)
	var s=g.rules.assault
	var stalled={}
	var prev={}
	var stuck=0
	for tick in 72000:
		await physics_frame
		if tick%600==0:print("MATCH ",tick/60," ",s.sector," ",s.phase," ",s.progress," ",s.counts," lives ",s.lives," outside ",s.evacuating)
		if tick%120==0:
			for p in g.players.values():
				if p.hp<=0 or p.collect>0 or p.position.distance_to(prev.get(p.uid,Vector3.INF))>1.3:stalled[p.uid]=0
				else:stalled[p.uid]=stalled.get(p.uid,0)+1
				prev[p.uid]=p.position
				if stalled[p.uid]>=3 and g.rules.prep==0:
					stuck+=1
					if stuck<8:print("STUCK ",p.uid,p.position," -> ",g.bot_brain.minds[p.uid].goal)
		if g.phase=="end":break
	print("RESULT ",g.phase," ",g.rules.winner," sector ",s.sector," stuck ",stuck)
	quit()

