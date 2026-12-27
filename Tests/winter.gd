extends SceneTree
# Contact sheet uses the game's own rig, clothing, animation and weapon code.
func _initialize():run.call_deferred()

func run():
	var camera=Camera3D.new()
	root.add_child(camera)
	camera.projection=Camera3D.PROJECTION_ORTHOGONAL
	camera.size=4.6
	camera.position=Vector3(0,2.1,10)
	var env=Environment.new()
	env.background_mode=Environment.BG_COLOR
	env.background_color=Color("313f59")
	camera.environment=env
	var failed=false
	for i in 8:
		var figure=preload("res://Player/pose.gd").new()
		root.add_child(figure)
		figure.setup(i%2)
		figure.position=Vector3((i%4-1.5)*1.95,2.23 if i<4 else .06,0)
		figure.rotation.y=PI+[.25,-.61,1.3,-1.34,.9,1.18,-.9,.61][i]
		for f in 20:
			figure.pose(1./60.,f/60.,8 if i in [3,6] else 7,0,
				Vector3(0,0,-6) if i==1 else Vector3.ZERO,i in [4,5],i==5,false,0.,false,false,i==0,1. if i==2 else 0.,Vector2.ZERO,i==7)
		var head=figure.rig.transform*figure.point("Head")
		var hand=figure.rig.transform*figure.point("Fingers.R")
		print("POSE ",i," ",figure.clip," head ",head," hand ",hand)
		if !head.is_finite() or !hand.is_finite() or figure.throw_tracks.size()<6:failed=true
		if i==2 and hand.y<.95:failed=true
		if i in [4,5] and head.y>.8:failed=true
		if i==7 and figure.item.visible:failed=true
		if i in [0,1,2,4,5]:
			var palm=figure.rig.transform*figure.skeleton.get_bone_global_pose(figure.bones["Hand.R"])
			var ball=palm.affine_inverse()*figure.item.position
			if absf(ball.x)>.02 or absf(ball.y-.27)>.03 or absf(ball.z+.427)>.03:failed=true
		if i in [3,6]:
			for pitch in [0.,-.85,.85]:
				for f in 24:figure.pose(1./60.,f/60.,8,0,Vector3.ZERO,false,false,false,pitch,false,i==6)
				var wrist=figure.rig.transform.basis*(figure.point("Hand.R")-figure.point("Chest"))
				var trigger=figure.rig.transform*figure.point("Fingers.R")
				var support=figure.item.transform.affine_inverse()*(figure.rig.transform*figure.point("Fingers.L"))
				if Vector2(wrist.x,wrist.z).length()<.20:failed=true
				if trigger.distance_to(figure.item.transform*Vector3(.068,-.16,.135))>.015:failed=true
				if support.x<-.14 or support.x>-.06 or absf(support.z)>.15:failed=true
			figure.pose(1.,0.,8,0)
	for i in 4:await process_frame
	if DisplayServer.get_name()!="headless":
		await RenderingServer.frame_post_draw
		root.get_texture().get_image().save_png("res://Tools/out/winter.png")
	print("FAIL rig" if failed else "PASS winter rig")
	quit(1 if failed else 0)
