extends SceneTree
const Pose=preload("res://Player/pose.gd")
const Face=preload("res://Player/expression.gd")
var fails=0
var capture=OS.get_cmdline_user_args().has("--capture")
func _initialize():run.call_deferred()

func check(ok,label):
	if !ok:fails+=1
	print("PASS " if ok else "FAIL ",label)

func shot(label):
	if !capture or DisplayServer.get_name()=="headless":return
	await process_frame
	await RenderingServer.frame_post_draw
	root.get_texture().get_image().save_png("res://Tools/out/"+label+".png")

func run():
	var camera=Camera3D.new()
	root.add_child(camera)
	camera.projection=Camera3D.PROJECTION_ORTHOGONAL
	camera.size=1.96
	camera.position=Vector3(0,1.23,10)
	var env=Environment.new()
	env.background_mode=Environment.BG_COLOR
	env.background_color=Color("2a364c")
	camera.environment=env
	var actors=[]
	for i in 6:
		var figure=Pose.new()
		root.add_child(figure)
		figure.setup(i%2)
		figure.position=Vector3((i%3-1)*1.09,-.60 if i>2 else .37,0)
		figure.rotation.y=PI+[.12,-.39,.31,-.23,-.15,.17][i]
		actors.append(figure)
		figure.pose(.02,0,7,0)
	for i in 6:
		var a=actors[i]
		var time=[0.,2.55,4.76,1.82,.4,.4][i]
		a.pose(.02,time,7,0,Vector3.ZERO,false,false,false,0.,false,false,i<4,1. if i==4 else 0.,Vector2.ZERO,false,false,60 if i==5 else 100)
	for i in 6:
		check(actors[i].meshes.PlayerHead.material_override.get_shader_parameter("expression")==[Face.REST,Face.LEFT,Face.GRIN,Face.CLOSED,Face.STRAIN,Face.HIT][i],"independent pose "+str(i))
	for i in 6:
		actors[i].item.visible=false
		for part in ["Jacket","Pants","Mittens","Boots"]:actors[i].meshes[part].visible=false
	await shot("portraits")
	for i in 6:
		for part in ["Jacket","Pants","Mittens","Boots"]:actors[i].meshes[part].visible=true
	var f=Face.new()
	var seen={}
	for i in 756:seen[f.advance(1./60.,i/60.,true,100,0.,false,false,false)]=true
	check(seen.has(Face.CLOSED) and seen.has(Face.HALF) and seen.has(Face.LAUGH) and seen.has(Face.RIGHT),"idle blinks and glances")
	check(f.advance(.02,0.,false,100,0.,true,false,false)==Face.THROW,"release")
	check(f.advance(.02,0.,false,78,0.,false,false,false)==Face.HIT,"hit interrupts cast")
	check(f.advance(.5,0.,false,78,0.,false,true,false)==Face.FOCUS,"recover to weapon")
	check(f.advance(.02,0.,false,78,0.,false,false,true)==Face.WIDE,"ride")
	if OS.get_cmdline_user_args().has("--film"):
		for i in 6:actors[i].visible=i==0
		var hero=actors[0]
		hero.position=Vector3.ZERO
		camera.size=1.18
		camera.position=Vector3(0,1.28,10)
		for i in 300:
			var t=i/30.
			hero.rotation.y=PI-.18+sin(t*.96)*.29
			var wind=clampf((t-6.3)*1.2,0.,1.) if t<7.4 else 0.
			hero.pose(1./30.,t,7,0,Vector3.ZERO,false,false,false,0.,i==222,false,t<6.,wind,Vector2.ZERO,false,false,70 if i>=254 else 100)
			await shot("expressions/%03d"%i)
	quit(fails)
