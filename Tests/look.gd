extends SceneTree
# Staged gameplay views for pose and layout review. No persistent user settings.
var g
var p
func _initialize():
	run.call_deferred()

func snap(label):
	for frame in 17:await process_frame
	await RenderingServer.frame_post_draw
	root.get_texture().get_image().save_png(ProjectSettings.globalize_path("res://Tools/out/"+label+".png"))

func run():
	g=preload("res://main.tscn").instantiate()
	root.add_child(g)
	await snap("hero")
	g.host(0,false)
	g.ui.set_process_input(false)
	g.set_physics_process(false)
	p=g.players[1]
	p.motion.grounded=true
	p.effects.times.clear()
	await snap("first")
	p.wind_ticks=48
	await snap("winding")
	p.wind_ticks=0
	await snap("resting")
	p.bag=[36,9,6,3,7,5]
	p.kinds=[1,3,4,5]
	g.ui.radial=true
	await snap("radial")
	g.ui.show_page("play")
	p.slot=1
	await snap("blizzard")
	p.slot=5
	await snap("heavy")
	p.slot=7
	var other
	g.joined(2,"Кедр",1)
	other=g.players[2]
	g.local_cmd[3]=0.0
	p.position=Vector3(-3.3,0,-4)
	other.position=Vector3(-.35,0,-4)
	other.motion.grounded=true
	other.yaw=1.32
	await snap("front")
	p.wind_ticks=48
	other.wind_ticks=48
	await snap("wind")
	g.set_process(false)
	p.wind_ticks=0
	other.wind_ticks=0
	p.shots+=1
	other.shots+=1
	g.view.update(.045)
	await snap("release")
	g.view.update(.13)
	await snap("follow")
	g.set_process(true)
	other.slot=1
	await snap("grip")
	other.yaw=.0
	await snap("side")
	other.motion.duck=true
	other.motion.slide=.55
	await snap("slide")
	g.view.set_process(false)
	g.set_process(false)
	g.view.hand.visible=false
	g.ui.hide()
	g.view.camera.position=Vector3(34,39,36)
	g.view.camera.look_at(Vector3(0,0,0))
	g.view.camera.fov=61
	await snap("yard")
	g.load_map(3)
	g.view.camera.position=Vector3(24,18,24)
	g.view.camera.look_at(Vector3(0,0,1))
	await snap("training")
	g.queue_free()
	await create_timer(.25).timeout
	quit()
