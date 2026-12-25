extends SceneTree
# Diagnostic wall time including presentation. VSync is left at its current setting.
func _initialize():run.call_deferred()
func run():
	var g=preload("res://main.tscn").instantiate()
	root.add_child(g)
	g.chosen_mode=3
	g.bot_count=9
	g.host(0,false)
	g.rules.prep=0
	g.ui.set_process_input(false)
	for on in [false,true]:
		g.settings.retro=on
		g.prefs.apply(g)
		await create_timer(.8).timeout
		var samples=[]
		var prev=Time.get_ticks_usec()
		for i in 150:
			await process_frame
			var stamp=Time.get_ticks_usec()
			samples.append((stamp-prev)/1000.)
			prev=stamp
		samples.sort()
		print("METRIC PS1 ",on," frame ms median ",samples[75]," p95 ",samples[142]," ticks ",g.tick)
	g.queue_free()
	await create_timer(.25).timeout
	quit()