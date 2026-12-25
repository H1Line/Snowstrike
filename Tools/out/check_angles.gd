extends SceneTree
const Hands=preload("res://Player/hands.gd")
func _initialize():run.call_deferred()
func run():
	var g=preload("res://main.tscn").instantiate()
	root.add_child(g)
	var menu=g.ui.front
	var panel=ColorRect.new()
	panel.color=Color("6080a1")
	panel.size=Vector2(1152,648)
	g.ui.add_child(panel)
	for i in 28:
		menu.preview_hand(0)
		var vp=g.ui.get_child(-1)
		var wrist=vp.get_child(0)
		var ball=wrist.get_child(-1)
		var camera=vp.get_child(1)
		var t=float(i%7)*.5-.5
		var b=floorf(i/7.)*.6-1.
		var facing=Hands.palm_frame(Vector3(-1.,.1,t),Vector3(-.25,1.,b))
		var axis=facing*(ball.position-Hands.CUFF)
		wrist.basis=Basis(Vector3.BACK,PI*.75-atan2(axis.y,axis.x))*facing
		camera.position=wrist.basis*(ball.position+Hands.CUFF)*.5+Vector3.BACK+Vector3.UP*.04
		camera.size=.55
		var img=TextureRect.new()
		img.texture=vp.get_texture()
		img.expand_mode=TextureRect.EXPAND_IGNORE_SIZE
		img.position=Vector2((i%7)*160,floorf(i/7.)*160)
		img.size=Vector2(160,160)
		panel.add_child(img)
	await create_timer(.15).timeout
	await RenderingServer.frame_post_draw
	root.get_texture().get_image().save_png("res://Tools/out/angles.png")
	quit()
