extends SceneTree
func _initialize():run.call_deferred()
func run():
	var g=preload("res://main.tscn").instantiate()
	root.add_child(g)
	g.host(0,false)
	g.set_physics_process(false)
	var p=g.players[1]
	p.motion.grounded=true
	p.effects.times.clear()
	for i in 30:await process_frame
	var h=g.view.hand
	g.set_process(false)
	for i in [0,48]:
		p.wind_ticks=i
		h.update(p,1.,0.,false,false,Vector2.ZERO,0.)
		await RenderingServer.frame_post_draw
		var im=root.get_texture().get_image()
		im.save_png("res://Tools/out/close_grip"+str(i)+".png")
		im.get_region(Rect2i(610,0 if i else 300,542,345)).save_png("res://Tools/out/closed"+str(i)+".png")
	g.queue_free()
	await process_frame
	quit()
