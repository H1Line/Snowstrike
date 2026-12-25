extends SceneTree
var fails=0
var g
func check(ok,label):
	if !ok:fails+=1
	print("PASS " if ok else "FAIL ",label)
func _initialize():run.call_deferred()

func click(button):
	var e=InputEventMouseButton.new()
	e.button_index=button
	e.pressed=true
	g.ui._input(e)
	await process_frame
	await RenderingServer.frame_post_draw

func run():
	if !OS.get_cmdline_user_args().has("--volatile"):
		quit(2)
		return
	g=preload("res://main.tscn").instantiate()
	root.add_child(g)
	g.set_physics_process(false)
	await create_timer(.4).timeout
	g.chosen_mode=3
	g.host(0,false)
	g.joined(-1,"Ally",0)
	g.joined(2,"Other",0)
	g.joined(3,"Enemy",1)
	var local=g.players[1]
	var a=g.players[-1]
	var b=g.players[2]
	var enemy=g.players[3]
	local.team=0
	a.team=0
	b.team=0
	enemy.team=1
	g.respawn_all()
	g.rules.step(5.,g.players)
	g.rules.assault.lives=0
	g.damage(local,200,3)
	local.wait=.001
	g.simulate(local)
	var view=g.view
	var old=g.local_cmd.duplicate()
	a.yaw=.75
	a.pitch=.16
	view.update(.016)
	check(view.focus==-1 and view.watching==-1 and view.hand.visible and !view.actors[-1].visible,"auto follow living bot")
	check(view.camera.position.distance_to(a.eye())<.05 and is_equal_approx(view.camera.rotation.y,a.yaw),"ally camera pose")
	await process_frame
	await RenderingServer.frame_post_draw
	root.get_texture().get_image().save_png(ProjectSettings.globalize_path("res://Tools/out/watch.png"))
	await click(MOUSE_BUTTON_LEFT)
	check(view.focus==2 and view.actors[-1].visible,"next ally")
	await click(MOUSE_BUTTON_RIGHT)
	check(view.focus==-1 and !g.ui.aiming,"previous ally")
	await click(MOUSE_BUTTON_WHEEL_DOWN)
	check(view.focus==2 and g.local_cmd==old and !g.ui.fire_pressed,"wheel leaves controls unchanged")
	g.drop(2)
	view.update(.016)
	check(view.focus==-1,"departed ally")
	g.damage(a,200,3)
	view.update(.016)
	check(view.watching==0 and view.focus==1 and !view.hand.visible,"no enemy fallback")
	g.spawn(a)
	view.update(.016)
	check(view.focus==-1,"ally is back")
	g.rules.assault.lives=1
	g.simulate(local)
	view.update(.016)
	check(view.focus==1 and view.watching==0 and local.hp==100 and view.hand.visible,"restore local control after actual respawn")
	await create_timer(.8).timeout
	g.leave()
	await create_timer(.5).timeout
	await RenderingServer.frame_post_draw
	g.queue_free()
	await create_timer(.4).timeout
	print("FAILURES ",fails)
	quit(fails)
