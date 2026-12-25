extends SceneTree
func _initialize():run.call_deferred()
func run():
	var h=load("res://Player/hands.gd").new()
	var p=load("res://Player/player.tscn").instantiate()
	root.add_child(p)
	p.spawn(Vector3.ZERO,0.)
	var c=Camera3D.new()
	root.add_child(c)
	var env=Environment.new()
	env.background_mode=Environment.BG_COLOR
	env.background_color=Color("a4b8ce")
	c.environment=env
	c.add_child(h)
	h.update(p,1.,0.,false,false,Vector2.ZERO,0.)
	h.left.visible=false
	var sheet=Image.create_empty(4*310,4*239,false,Image.FORMAT_RGB8)
	for i in 16:
		var j=i%4
		var k=floori(i/4.)
		h.close_grip(1.)
		h.right.rotation=Vector3([.23,.31,.415,.52][k],[.14,.33,.53,.78][j],[-.63,-.83,-1.07,-1.24][k])
		h.item.basis=Basis.IDENTITY.scaled(Vector3.ONE*.81)
		h.item.position=Vector3(.289,-.196,-.72)
		h.right.position=h.item.position-h.right.basis*(h.grasp.get_bone_global_pose(1)*h.PALM_CENTER)
		await process_frame
		await RenderingServer.frame_post_draw
		var im=root.get_texture().get_image()
		im.convert(Image.FORMAT_RGB8)
		sheet.blit_rect(im,Rect2i(610,353,310,239),Vector2i(j*310,k*239))
	sheet.save_png("res://Tools/out/poses.png")
	quit()
