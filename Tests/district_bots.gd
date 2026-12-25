extends SceneTree
func _initialize():run.call_deferred()
func run():
	seed(1998)
	var g=preload("res://MatchManager/match.gd").new()
	g.assault_map=preload("res://Maps/Neighbourhood.tscn")
	root.add_child(g)
	g.chosen_mode=3
	g.dedicated=true
	g.net.local=0
	g.bot_count=10
	g.host(0,false)
	var s=g.rules.assault
	var fails=0
	var moves={"dash":0,"slide":0,"jump":0,"pad":0,"zip":0}
	for i in 4:
		s.previous=-1
		s.open_sector(i)
		s.phase=s.Phase.NORMAL
		g.rules.prep=0
		g.respawn_all()
		var reached=[{},{}]
		var sites=[{},{}]
		var moving=0
		var alive=0
		var shots=0
		for p in g.players.values():shots-=p.shots
		for tick in 1080:
			await physics_frame
			if s.sector!=i:break
			for p in g.players.values():
				if p.hp<=0:continue
				var occupied=g.arena.level.occupied(p.position)
				if !occupied.is_empty():reached[p.team][p.uid]=true
				for zone in occupied:sites[p.team][zone]=true
				if p.motion.dash_ticks>0:moves.dash+=1
				if p.motion.slide>0:moves.slide+=1
				if p.motion.jumped:moves.jump+=1
				if p.motion.transit.flight>0:moves.pad+=1
				if p.motion.transit.active>=0:moves.zip+=1
				alive+=1
				if p.velocity.length()>1:moving+=1
		for p in g.players.values():
			shots+=p.shots
			if !reached[p.team].has(p.uid):print("OUTSIDE ",p.uid," ",p.position)
		var ok=shots>0 and moving>.55*alive and sites[0].size()==s.level.sections[i].zones.size() and sites[1].size()==sites[0].size()
		print("METRICS ",sites," moving ",roundi(100.*moving/maxi(alive,1)),"% ",moves)
		print("PASS " if ok else "FAIL ","sector ",i," reached ",reached[0].size(),"/",reached[1].size()," shots ",shots)
		if !ok:fails+=1
	if moves.values().min()==0:
		print("FAIL missing movement ",moves)
		fails+=1
	quit(fails)
