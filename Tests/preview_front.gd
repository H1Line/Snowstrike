extends SceneTree
# Diagnostic camera for the prototype, isolated from normal play.
var g
func _initialize():run.call_deferred()
func shot(label):
	await process_frame
	await RenderingServer.frame_post_draw
	root.get_texture().get_image().save_png(ProjectSettings.globalize_path("res://Tools/out/"+label+".png"))
func run():
	g=preload("res://main.tscn").instantiate()
	g.assault_map=null
	root.add_child(g)
	await RenderingServer.frame_post_draw
	await shot("roles")
	g.chosen_mode=3
	g.host(0,false)
	g.joined(2,"Кедр",1)
	g.joined(3,"Север",0)
	g.players[1].team=0
	g.players[2].team=1
	g.players[3].team=0
	g.respawn_all()
	g.set_physics_process(false)
	g.ui.set_process_input(false)
	g.ui.feed.clear()
	var p=g.players[1]
	g.rules.prep=0
	g.local_cmd[3]=-.08
	p.position=Vector3(-53,.01,-14)
	p.kind=4
	p.bag[4]=8
	p.effects.times.clear()
	g.players[2].position=Vector3(-45,.01,-13)
	g.players[3].position=Vector3(-46,.01,-15)
	g.players[2].hp=0
	g.rules.step(3.,g.players)
	g.players[2].hp=100
	g.rules.step(.1,g.players)
	await create_timer(.61).timeout
	await shot("contest")
	g.set_process(false)
	g.view.hand.visible=false
	g.ui.hide()
	var camera=g.view.camera
	for i in 3:
		g.rules.assault.open_sector(i)
		g.arena.front.unlock(i)
		g.view.objectives.update(g)
		camera.position=[Vector3(-63,22,10),Vector3(-14,28,8),Vector3(31,17,-6)][i]
		camera.look_at([Vector3(-42,0,0),Vector3(3,0,0),Vector3(49,0,2)][i])
		camera.fov=75.
		await shot("court"+str(i))
	g.rules.assault.open_sector(0)
	g.view.objectives.update(g)
	g.arena.front.unlock(0)
	camera.position=Vector3(0,126,10)
	camera.look_at(Vector3.ZERO)
	camera.fov=49.
	await shot("sectors")
	g.queue_free()
	await create_timer(.3).timeout
	print("PASS capture and layout")
	quit()
