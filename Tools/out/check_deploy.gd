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
	g.ui.show_page("gadgets")
	for id in [10,11,12]:
		g.ui.front.handle("device/"+str(id))
		await shot("device"+str(id))
	g.ui.front.handle("use_gadget")
	g.ui.front.selected_slot=4
	g.ui.show_page("loadout")
	await shot("new_slots")
	g.host(0,false)
	g.set_physics_process(false)
	var p=g.players[1]
	g.rules.prep=0
	p.effects.times.clear()
	for id in [10,11,12]:
		p.configure([[id],[]])
		p.spawn(Vector3(-8,.04,0),-PI/2)
		p.slot=id
		g.local_cmd[2]=p.yaw
		await shot("hands"+str(id))
	g.snow.field.build(g,1,11,1,p.team,Vector3(-4,0,.7),PI/2)
	g.snow.field.build(g,2,12,1,p.team,Vector3(-2,0,-1.7),-PI/2)
	await shot("placed")
	g.ui.show_page("gear")
	await shot("new_receivers")
	g.shutdown()
