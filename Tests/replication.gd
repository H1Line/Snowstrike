extends SceneTree
# Test-only driver. Runs in three isolated editor processes over the normal ENet session.
var seen={}
func _initialize():run.call_deferred()
func run():
	var g=preload("res://main.tscn").instantiate()
	root.add_child(g)
	var host=g.net.server
	var district=OS.get_cmdline_user_args().has("res://Maps/Neighbourhood.tscn")
	var late=OS.get_cmdline_user_args().has("--late")
	var s=g.rules.assault
	s.capture=s.capture.duplicate()
	s.capture.hold_seconds=.5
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
					for i in s.progress.size():s.claim(g.rules,i)
				2:
					if s.phase!=s.Phase.NORMAL:continue
					s.progress[0]=.45
					g.important=true
				3:s.start_counter()
				4:
					if g.players.size()<3:continue
				5:s.resolve(g.rules,false)
				6:
					for i in s.progress.size():s.claim(g.rules,i)
				7:
					if s.phase!=s.Phase.NORMAL:continue
					for i in s.progress.size():s.claim(g.rules,i)
				8:
					if district:
						if s.sector!=3 or s.phase!=s.Phase.NORMAL:continue
						for i in s.progress.size():s.claim(g.rules,i)
				9:
					if g.phase!="end":continue
					if g.phase=="end" and g.rules.winner==0:
						print("PASS host")
						quit()
						return
			next=now+800
			step+=1
		elif g.phase in ["play","end"]:
			if s.hold>0. and s.controls_sector():seen.hold=true
			if s.phase==s.Phase.ADVANCE and s.sector==1 and s.lives==s.reserve.initial+2*s.reserve.first_capture and !s.level.gates[0].visible:seen.advance=true
			if district and s.sector==1 and s.evacuating==0 and s.level.outside_front(g.players[g.net.local].position) and g.players[g.net.local].hp<100:seen.zone_damage=true
			if s.phase==s.Phase.COUNTER and s.remaining>0 and s.progress[0]==0. and s.uses==1:seen.counter=true
			if seen.has("counter") and s.phase==s.Phase.NORMAL and is_equal_approx(s.progress[0],.45):seen.restored=true
			if g.phase=="end":
				var ok=seen.has("hold") and seen.has("counter") and seen.has("restored") and (late or (seen.has("advance") and (!district or seen.has("zone_damage")))) and s.lives==s.reserve.initial+(6 if district else 4)*s.reserve.first_capture and g.rules.winner==0
				print("PASS " if ok else "FAIL ",seen)
				quit(0 if ok else 1)
				return
	print("FAIL timeout ",seen)
	quit(1)
