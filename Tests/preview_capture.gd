extends SceneTree
# Render the assault overlay in different match states without changing the saved profile.
func _initialize():run.call_deferred()

func screenshot(label):
	for frame in 5:await process_frame
	await RenderingServer.frame_post_draw
	var pixels=root.get_texture().get_image()
	pixels.save_png(ProjectSettings.globalize_path("res://Tools/out/district/"+label+".png"))
	pixels.resize(960,540,Image.INTERPOLATE_LANCZOS)
	pixels.save_png(ProjectSettings.globalize_path("res://Tools/out/district/"+label+"_s.png"))

func run():
	if !OS.get_cmdline_user_args().has("--volatile"):
		quit(2)
		return
	var g=preload("res://main.tscn").instantiate()
	root.add_child(g)
	g.set_physics_process(false)
	await create_timer(.25).timeout
	g.chosen_mode=3
	g.host(0,false)
	var s=g.rules.assault
	var p=g.players[g.net.local]
	p.spawn(Vector3(-133,3.47,20),0)
	g.local_cmd[2]=-2.48
	g.local_cmd[3]=-.2
	await screenshot("preparation")
	g.rules.prep=0
	s.phase=s.Phase.NORMAL
	s.progress=[.64,.27]
	s.status=[s.TAKING,s.CONTESTED]
	await screenshot("capture")
	p.spawn(Vector3(-154,0,40),-PI*.5)
	g.local_cmd[2]=-PI*.5
	g.local_cmd[3]=0.
	await screenshot("approach")
	s.controlled=[true,true]
	s.status=[s.DONE,s.REVERSING]
	s.progress=[1.,.89]
	await screenshot("reverse")
	s.status=[s.DONE,s.DONE]
	s.progress=[1.,1.]
	s.hold=2.2
	await screenshot("hold_both")
	s.transition(1)
	await screenshot("transfer")
	s.phase=s.Phase.COUNTER
	s.remaining=24.
	s.status=[s.TAKING,s.IDLE]
	s.progress=[.46,0.]
	await screenshot("counter")
	s.phase=s.Phase.NORMAL
	s.open_sector(3)
	await screenshot("final_zone")
	g.shutdown()
