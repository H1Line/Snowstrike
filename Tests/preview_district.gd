extends SceneTree
# Screenshots rendered from the actual level in Godot.
func _initialize():run.call_deferred()

func run():
	var level=load("res://Maps/Neighbourhood.tscn").instantiate()
	root.add_child(level)
	print("VALIDATION ",level.validate())
	level.activate(0,-1)
	var camera=Camera3D.new()
	root.add_child(camera)
	camera.current=true
	camera.far=640
	camera.fov=52
	for frame in [
		["bank",Vector3(-143.5,1.68,19),Vector3(-140,1.52,27)],
		["stairs",Vector3(-70,4,-21),Vector3(-61,3.8,-35)],
		["mains",Vector3(-35,9,1),Vector3(-24,4,-22)],
		["rear",Vector3(-42,14,-67),Vector3(-33,4,-54)],
		["garages",Vector3(-147,25,71),Vector3(-120,1,34)],
		["school",Vector3(-67,24,-19),Vector3(-44,2,11)],
		["sector_b",Vector3(-113,90,-19),Vector3(-40,2,-19)],
		["boiler",Vector3(-69,24,-23),Vector3(-37,2,-53)],
		["park",Vector3(10,25,50),Vector3(40,1,19)],
		["courtyard",Vector3(-140,18,16),Vector3(-125,2,-3)],
		["playground",Vector3(56,26,103),Vector3(40,2,63)],
		["grove",Vector3(15,24,21),Vector3(40,1,-10)],
		["fort",Vector3(77,32,1),Vector3(120,1,-26)],
		["lane",Vector3(-134,1.66,35),Vector3(-113,2,31)],
		["square",Vector3(36,1.66,35),Vector3(41,2.4,22)],
		["overview",Vector3(-72,237,192),Vector3(0,0,0)]
	]:
		camera.position=frame[1]
		camera.look_at(frame[2])
		if frame[0]=="overview":
			level.get_node("Environment/Twilight").environment.fog_enabled=false
			camera.projection=Camera3D.PROJECTION_ORTHOGONAL
			camera.size=225
			for mesh in level.find_children("*","MeshInstance3D",true,false):mesh.visibility_range_end=0
		for i in 5:await process_frame
		await RenderingServer.frame_post_draw
		var screenshot=root.get_texture().get_image()
		screenshot.save_png(ProjectSettings.globalize_path("res://Tools/out/district/"+frame[0]+".png"))
		screenshot.resize(800,450,Image.INTERPOLATE_LANCZOS)
		screenshot.save_png(ProjectSettings.globalize_path("res://Tools/out/district/"+frame[0]+"_s.png"))
		print("SHOT ",frame[0]," draws ",RenderingServer.get_rendering_info(RenderingServer.RENDERING_INFO_TOTAL_DRAW_CALLS_IN_FRAME))
	quit()
