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
	g.ui.front.selected_slot=4
	g.ui.show_page("loadout")
	career.toggle_gadget(12)
	await shot("fort_slot")
	g.host(0,false)
	g.set_physics_process(false)
	var p=g.players[1]
	g.rules.prep=0
	for id in [11,12]:
		p.configure([[id],[]])
		p.spawn(Vector3(-8,.04,0),-PI/2)
		p.slot=id
		g.local_cmd[2]=p.yaw
		await shot("slot_hud"+str(id))
	g.shutdown()
