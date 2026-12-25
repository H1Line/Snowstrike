extends SceneTree
func _initialize():
	stage.call_deferred()
func stage():
	root.size=Vector2i(1280,720)
	var a=preload("res://Maps/arena.gd").new()
	root.add_child(a)
	a.build(0)
	var camera=Camera3D.new()
	root.add_child(camera)
	camera.position=Vector3(0,57,32)
	camera.look_at(Vector3.ZERO)
	camera.fov=47
	for i in 12:await process_frame
	await RenderingServer.frame_post_draw
	root.get_texture().get_image().save_png(ProjectSettings.globalize_path("res://Tools/out/"+("gray" if a.gray else "courtyard")+".png"))
	quit()