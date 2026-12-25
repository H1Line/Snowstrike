extends SceneTree
const Kit=preload("res://Assets/kit.gd")
const rows=["orb0","orb1","orb4","orb2","orb3","orb5","mini","standard","heavy","flurry","icicle","lobber","snowstorm","polar","drift","pad","post","crate","fir","tree","lamp","bench","barrier","plow","flag","beacon","gate","booth","tower","snowman","elite","chest","garage","slide"]
func _initialize():run.call_deferred()
func run():
	var scene=Node3D.new()
	root.add_child(scene)
	var camera=Camera3D.new()
	scene.add_child(camera)
	camera.projection=Camera3D.PROJECTION_ORTHOGONAL
	camera.size=12.6
	camera.position=Vector3(0,0,20)
	var env=Environment.new()
	env.background_mode=Environment.BG_COLOR
	env.background_color=Color("d8d6df")
	camera.environment=env
	for i in rows.size():
		var id=rows[i]
		var obj=Kit.model("front/"+id,scene)
		var m=obj.find_children("*","MeshInstance3D",true,false)[0]
		var dir=1.13 if i>=6 and i<=13 else (-2.72 if id=="bench" else -.39)
		obj.basis=Basis(Vector3.RIGHT,.63 if id=="pad" else .18)*Basis(Vector3.UP,dir)
		var area=m.global_transform*m.get_aabb()
		var ratio=minf(2.6/area.size.x,1.8/area.size.y)
		obj.scale*=ratio
		obj.position=Vector3(-7.75+i%6*3.1,5.2-floori(i/6.)*2.08,0)-area.get_center()*ratio
	await process_frame
	await RenderingServer.frame_post_draw
	root.get_texture().get_image().save_png(ProjectSettings.globalize_path("res://Tools/out/studies.png"))
	print("PASS studies ",rows.size())
	quit()