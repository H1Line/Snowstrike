extends SceneTree
# Diagnostic only. Default tuning, no author-supplied result expected.
func _initialize():run.call_deferred()
func run():
	var args=OS.get_cmdline_user_args()
	var trial=int(args[0]) if args.size()>0 else 9813
	print("TRIAL ",trial)
	seed(trial)
	var g=preload("res://MatchManager/match.gd").new()
	root.add_child(g)
	g.assault_map=preload("res://Maps/Neighbourhood.tscn")
	g.dedicated=true
	g.net.local=0
	g.chosen_mode=3
	g.bot_count=10
	g.host(0,false)
	g.rules.assault.capture=g.rules.assault.capture.duplicate()
	g.rules.assault.capture.reversal=1./40.
	var last=""
	var start=Time.get_ticks_msec()
	var deaths=0
	var max_gear=0
	var first=0.
	for i in 50000:
		await physics_frame
		var r=g.rules
		var s=r.assault
		if i%30==0:
			deaths=0
			for p in g.players.values():
				deaths+=p.deaths
				max_gear=maxi(p.owned.size()-1,max_gear)
				if r.prep<=0 and first==0 and p.team==s.attack and !g.arena.level.occupied(p.position).is_empty():first=i/60.
		var state=str(r.round_no," ",s.sector," ",r.scores)
		if state!=last or i%3600==0:
			print("METRIC tick=",i," round/sector/scores ",state," lives=",s.lives," outs=",deaths," maxgear=",max_gear," status=",s.status," progress=",s.progress)
			last=state
		if args.has("trace") and i%600==0:
			print("TRACE ",s.status," ",s.progress)
			for p in g.players.values():
				print(p.uid," ",p.position.snapped(Vector3.ONE)," hp=",p.hp," gear=",p.slot," ammo=",p.available())
		if g.phase=="end":
			print("MATCH ticks=",i," ms=",Time.get_ticks_msec()-start," first arrival=",first," winner=",r.winner," deaths=",deaths," gear=",max_gear)
			quit(0 if s.attack==0 and r.round_no==1 and r.winner in [0,1] else 1)
			return
	print("FAIL timeout")
	quit(1)
