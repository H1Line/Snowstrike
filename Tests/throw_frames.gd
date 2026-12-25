extends SceneTree
# Contact sheet sampled at 60 Hz with the actual camera, rig and equipment.
func _initialize():run.call_deferred()
func run():
	if !OS.get_cmdline_user_args().has("--volatile"):
		quit(2)
		return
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
	await capture(g,h,p,77.,48,"overhand")
	await capture(g,h,p,110.,48,"overhand_wide")
	await capture(g,h,p,55.,1,"overhand_tap")
	g.queue_free()
	await process_frame
	quit()

func capture(g,h,p,fov,ticks,label):
	g.view.camera.fov=fov
	p.wind_ticks=0
	h.update(p,1.,0.,false,false,Vector2.ZERO,0.)
	var sheet=Image.create_empty(1440,810,false,Image.FORMAT_RGB8)
	var frames=[0,2,4,9,48,49,52,56,60,66,71,78] if ticks==48 else [0,1,2,4,6,8,10,12,16,20,24,30]
	for tick in range(ticks+31):
		p.wind_ticks=tick if tick<=ticks else 0
		h.update(p,1./60.,tick/60.,tick==ticks+1,false,Vector2.ZERO,0.)
		if tick not in frames:continue
		await RenderingServer.frame_post_draw
		var im=root.get_texture().get_image()
		im.convert(Image.FORMAT_RGB8)
		var k=frames.find(tick)
		im.resize(480,270,Image.INTERPOLATE_LANCZOS)
		sheet.blit_rect(im,Rect2i(120,0,360,270),Vector2i(k%4*360,floori(k/4.)*270))
	sheet.save_png("res://Tools/out/"+label+".png")
