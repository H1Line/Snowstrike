extends SceneTree
# Test-only driver. Runs in three isolated editor processes over the normal ENet session.
var seen={}
func _initialize():run.call_deferred()
func run():
	var g=preload("res://main.tscn").instantiate()
	root.add_child(g)
	var host=g.net.server
	var late=OS.get_cmdline_user_args().has("--late")
	var s=g.rules.assault
	var start=Time.get_ticks_msec()
	var step=0
	var next=0
	while Time.get_ticks_msec()-start<18000:
		await physics_frame
		var now=Time.get_ticks_msec()
		if host:
			if g.players.size()<2 and step==0:continue
			if now<next:continue
			match step:
				0:
					g.start()
					g.rules.prep=0
					s.config=s.config.duplicate()
					s.config.transition_seconds=1.
				1:
					for i in 2:s.claim(g.rules,i)
				2:
					if s.phase!=s.Phase.NORMAL:continue
					s.horn=true
					s.progress[0]=.45
					g.important=true
				3:s.start_counter()
				4:
					if g.players.size()<3:continue
				5:s.resolve(g.rules,false)
				6:
					for i in 2:s.claim(g.rules,i)
				7:
					if s.phase!=s.Phase.NORMAL:continue
					s.claim(g.rules,0)
				8:
					if g.phase=="end" and g.rules.winner==0:
						print("PASS host")
						quit()
						return
			next=now+800
			step+=1
		elif g.phase in ["play","end"]:
			if s.phase==s.Phase.ADVANCE and s.sector==1 and s.lives==40 and !s.level.gates[0].visible:seen.advance=true
			if s.horn and s.sector==1:seen.horn=true
			if s.phase==s.Phase.COUNTER and s.remaining>0 and s.progress[0]==0. and s.uses==1:seen.counter=true
			if seen.has("counter") and s.phase==s.Phase.NORMAL and is_equal_approx(s.progress[0],.45):seen.restored=true
			if g.phase=="end":
				var ok=seen.has("counter") and seen.has("restored") and (late or (seen.has("horn") and seen.has("advance"))) and s.lives==50 and g.rules.winner==0
				print("PASS " if ok else "FAIL ",seen)
				quit(0 if ok else 1)
				return
	print("FAIL timeout ",seen)
	quit(1)
