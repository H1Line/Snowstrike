extends SceneTree
# Inspect each centred pose and check the same input path as normal play.
var g
var fails=0
func _initialize():
	stage.call_deferred()

func check(ok,label):
	if !ok:fails+=1
	print("PASS " if ok else "FAIL ",label)

func right(down):
	var e=InputEventMouseButton.new()
	e.button_index=MOUSE_BUTTON_RIGHT
	e.pressed=down
	g.ui._input(e)

func shot(label):
	await create_timer(.39).timeout
	await RenderingServer.frame_post_draw
	root.get_texture().get_image().save_png(ProjectSettings.globalize_path("res://Tools/out/"+label+".png"))

func stage():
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
	right(true)
	check(!g.ui.aiming,"RMB inactive with hands")
	p.wind_ticks=4
	await physics_frame
	g.view.trace_throw()
	check(g.view.guide.is_empty(),"quick taps do not flash guide")
	p.wind_ticks=48
	g.local_cmd[3]=-.08
	p.pitch=-.08
	await physics_frame
	g.view.trace_throw()
	check(!g.view.guide.is_empty(),"guide while winding up")
	await shot("guide")
	p.wind_ticks=0
	await physics_frame
	g.view.trace_throw()
	check(g.view.guide.is_empty(),"guide removed on release")
	# End on Polar for the zoom and scoped movement checks below.
	for i in [p.C.GUIDED]+g.net.career.PRICE.keys():
		p.slot=i
		right(true)
		await shot("aim"+str(i))
		check(g.view.aim>.99 and (g.view.camera.fov<g.settings.fov-10 if i==p.C.SNIPER else absf(g.view.camera.fov-g.settings.fov)<.2) and absf(g.view.hand.item.position.x)<.001,"centred slot "+str(i+1))
		# Project the initial direction, before gravity, through the actual ADS camera.
		var gear=p.C.items[i]
		seed(9813+i)
		var offset=Vector2.ZERO
		var samples=256 if gear.scatter>0 else 1
		for n in samples:
			p.cool=0.
			p.stock[i]=gear.capacity
			p.bag[0]=36
			g.snow.launch(p)
			for ball in g.snow.balls.values():
				offset+=g.view.camera.unproject_position(ball[0]+ball[1].normalized()*10.)-root.get_visible_rect().size*.5
			g.snow.balls.clear()
		offset/=float(samples*gear.count)
		check(offset.length()<(5. if gear.scatter>0 else .1),"initial aim "+gear.title+" offset px "+str(offset))
		var middle=InputEventMouseButton.new()
		middle.button_index=MOUSE_BUTTON_MIDDLE
		middle.pressed=true
		if i!=p.C.SNIPER:
			g.ui._input(middle)
			check(g.view.scope_index==0 and g.view.zoom==1.,"fixed 1x reflex")
		else:
			for factor in [4,6,2]:
				g.ui._input(middle)
				await shot("scope"+str(factor))
				var ratio=tan(deg_to_rad(g.settings.fov*.5))/tan(deg_to_rad(g.view.camera.fov*.5))
				check(absf(ratio-factor)<.03,"scope magnification "+str(factor))
	var motion=InputEventMouseMotion.new()
	motion.relative=Vector2(50,0)
	var before=g.local_cmd[2]
	g.ui._input(motion)
	check(absf(g.local_cmd[2]-before)<50*g.settings.sensitivity*.00085,"zoomed sensitivity reduced")
	p.refill=.7
	await create_timer(.22).timeout
	check(g.view.aim==0,"refill lowers item")
	p.refill=0
	await create_timer(.22).timeout
	check(g.view.aim>.99,"resume while RMB held")
	await create_timer(.25).timeout
	var scoped=g.view.camera.fov
	p.motion.dash_ticks=12
	await create_timer(.32).timeout
	check(absf(g.view.camera.fov-scoped)<.2,"dash leaves ADS magnification intact")
	right(false)
	await create_timer(.43).timeout
	check(g.view.camera.fov>g.settings.fov+3 and g.view.camera.fov<=g.settings.fov+4.01,"small dash FOV pulse")
	p.motion.dash_ticks=0
	p.motion.slide=.4
	await create_timer(.35).timeout
	check(absf(g.view.camera.fov-g.settings.fov-2.5)<.2,"slide FOV")
	g.settings.fx=false
	await create_timer(.4).timeout
	check(absf(g.view.camera.fov-g.settings.fov)<.2,"disable movement FOV")
	g.settings.fx=true
	p.motion.slide=0.
	await create_timer(.5).timeout
	check(g.view.aim==0 and absf(g.view.camera.fov-g.settings.fov)<1,"FOV restored")
	right(true)
	await create_timer(.21).timeout
	p.slot=7
	await process_frame
	await process_frame
	check(!g.ui.aiming and g.view.aim==0,"switch to hands cancels aim")
	p.slot=4
	right(true)
	await create_timer(.21).timeout
	g.ui.show_page("pause")
	await process_frame
	await process_frame
	check(!g.ui.aiming,"pause clears zoom")
	g.queue_free()
	await create_timer(.2).timeout
	print("FAILURES ",fails)
	quit(fails)
