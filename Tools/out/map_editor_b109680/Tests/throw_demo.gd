extends SceneTree
# Fixed-step staging of a pair of real throws, recorded with --write-movie.
func _initialize():
	stage.call_deferred()

func stage():
	var g=preload("res://main.tscn").instantiate()
	root.add_child(g)
	g.host(0,false)
	g.set_physics_process(false)
	g.ui.set_process_input(false)
	g.joined(2,"Кедр",1)
	g.ui.feed.clear()
	var local=g.players[1]
	var other=g.players[2]
	local.position=Vector3(-3.3,.04,-4)
	other.position=Vector3(.32,.04,-4)
	g.local_cmd[3]=-.08
	local.pitch=-.08
	other.yaw=PI/2
	other.pitch=-.08
	for p in [local,other]:
		p.motion.grounded=true
		p.effects.times.clear()
	for i in 145:
		await physics_frame
		for p in [local,other]:
			p.equip([i,Vector2.ZERO,0.,0.,0,7,0],-1)
			p.throw_tick(16 if i>=24 and i<86 else 0,g.snow)
		g.snow.step(1./60,g.get_world_3d().direct_space_state,g.players)
		g.view.trace_throw()
		if i in [77,91,99,112]:
			await RenderingServer.frame_post_draw
			root.get_texture().get_image().save_png(ProjectSettings.globalize_path("res://Tools/out/arc%d.png"%i))
	print("HP after exchange ",local.hp," ",other.hp)
	quit(0 if local.hp==64 and other.hp==64 else 1)