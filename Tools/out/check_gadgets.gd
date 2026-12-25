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
	var career=g.net.career
	career.unlock_all()
	career.toggle_weapon(8)
	career.toggle_weapon(2)
	career.toggle_gadget()
	career.toggle_snow(4)
	for page in ["loadout","gear","gadgets","home"]:
		g.ui.show_page(page)
		await shot(page+"_new")
	g.host(0,false)
	g.set_physics_process(false)
	g.ui.set_process_input(false)
	g.ui.feed.clear()
	var p=g.players[1]
	p.motion.grounded=true
	p.effects.times.clear()
	p.position=Vector3(-8,.04,0)
	p.kind=4
	p.slot=9
	g.rules.prep=0
	await shot("gadget_hud")
	p.slot=7
	p.kind=0
	await shot("hand_hud")
	p.slot=9
	p.kind=4
	var enemy=g.add_player(56)
	enemy.team=1-p.team
	enemy.spawn(p.position+Vector3.RIGHT*14,PI/2)
	enemy.slot=9
	enemy.kind=1
	enemy.bag[1]=5
	print("start ",p.yaw,enemy.position, g.snow.launch(enemy),g.snow.balls)
	g.snow.step(1./60,g.get_world_3d().direct_space_state,g.players)
	print("Incoming ",g.snow.warning(p))
	g.ui.aiming=true
	await shot("gadget_warn")
	g.leave()
	g.queue_free()
	await process_frame
	quit()
