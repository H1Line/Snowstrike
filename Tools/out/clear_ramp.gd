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
	g.chosen_mode=3
	g.host(0,false)
	g.set_physics_process(false)
	g.ui.set_process_input(false)
	g.ui.feed.clear()
	var p=g.players[1]
	p.motion.grounded=true
	p.effects.times.clear()
	p.spawn(Vector3(-126,.04,36.4),0.)
	g.local_cmd[2]=0.
	g.rules.assault.phase=g.rules.assault.Phase.NORMAL
	g.rules.prep=0
	p.slot=7
	g.local_cmd[3]=-.16
	await shot("clear_ramp")
	g.shutdown()
