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
	for page in ["gear","home","settings"]:
		g.ui.show_page(page)
		await shot("clean_"+page)
	g.shutdown()
