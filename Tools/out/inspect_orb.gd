extends SceneTree
var g
func _initialize():run.call_deferred()
func shot(label):
	await create_timer(.39).timeout
	await RenderingServer.frame_post_draw
	root.get_texture().get_image().save_png(ProjectSettings.globalize_path("res://Tools/out/"+label+".png"))
func run():
	g=preload("res://main.tscn").instantiate()
	root.add_child(g)
	g.host(0,false)
	g.set_physics_process(false)
	g.ui.set_process_input(false)
	g.ui.feed.clear()
	var p=g.players[1]
	p.motion.grounded=true
	p.effects.times.clear()
	p.position=Vector3(-8,.04,0)
	g.rules.prep=0
	p.slot=7
	g.local_cmd[3]=-.31
	for k in [0,4]:
		p.kind=k
		p.bag[k]=5
		p.wind_ticks=0
		await shot("orb_idle"+str(k))
		p.wind_ticks=48
		await shot("orb_wind"+str(k))
	g.shutdown()
