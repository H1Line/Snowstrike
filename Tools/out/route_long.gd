extends SceneTree
func _initialize():run.call_deferred()
func run():
	seed(int(OS.get_cmdline_user_args()[0]))
	var g=preload("res://MatchManager/match.gd").new()
	root.add_child(g)
	g.chosen_mode=3
	g.dedicated=true
	g.net.local=0
	g.bot_count=10
	g.host(0,false)
	g.rules.prep=0
	var samples={}
	var dirs={}
	var reversals=0
	var stalls=0
	var measurements=0
	var consecutive={}
	var longest=0
	var shots=0
	for tick in 5400:
		await physics_frame
		for p in g.players.values():
			if g.phase!='play':continue
			var m=g.bot_brain.minds.get(p.uid)
			if !m or p.hp<=0:
				samples.erase(p.uid)
				consecutive.erase(p.uid)
				dirs.erase(p.uid)
				continue
			var v=Vector2(p.velocity.x,p.velocity.z)
			if v.length()>.5:
				if dirs.has(p.uid) and dirs[p.uid].dot(v.normalized())<-.7:reversals+=1
				dirs[p.uid]=v.normalized()
			if tick%90!=0:continue
			var blocked=false
			if samples.has(p.uid) and p.position.distance_to(m.goal)>2 and p.collect<=0:
				measurements+=1
				if p.position.distance_to(samples[p.uid])<.65:
					stalls+=1
					blocked=true
					if stalls<8:print("STALL ",p.uid," ",p.position," goal ",m.goal," path ",m.path.size())
			consecutive[p.uid]=consecutive.get(p.uid,0)+1 if blocked else 0
			longest=maxi(longest,consecutive[p.uid])
			samples[p.uid]=p.position
	for p in g.players.values():shots+=p.shots
	print("ROUTES stalls=",stalls,"/",measurements," consecutive=",longest," reversals=",reversals," shots=",shots," sector=",g.rules.assault.sector)
	quit(0 if measurements>20 and longest<3 and stalls<measurements*.12 and reversals<160 and shots>20 else 1)
