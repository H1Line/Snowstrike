extends SceneTree
# Bake transparent portraits from the in-game skeleton, poses, gear and materials.
const Kit=preload("res://Assets/kit.gd")
const Pose=preload("res://Player/pose.gd")
var vp=SubViewport.new()
var stage=Node3D.new()
var cam=Camera3D.new()
var ink=ShaderMaterial.new()
var sprites={}

func _initialize():
	bake.call_deferred()

func bake():
	vp.size=Vector2i(928,928)
	vp.transparent_bg=true
	vp.msaa_3d=Viewport.MSAA_4X
	vp.render_target_update_mode=SubViewport.UPDATE_ALWAYS
	root.add_child(vp)
	vp.add_child(stage)
	vp.add_child(cam)
	cam.fov=39.
	cam.position=Vector3(0,1.12,3.35)
	cam.look_at(Vector3(0,.92,0))
	ink.shader=preload("res://Assets/player_ink.gdshader")
	var key=DirectionalLight3D.new()
	key.rotation_degrees=Vector3(-44,-36,0)
	key.light_energy=1.48
	vp.add_child(key)
	var env=Environment.new()
	env.ambient_light_source=Environment.AMBIENT_SOURCE_COLOR
	env.ambient_light_color=Color("f7f6ff")
	env.ambient_light_energy=.73
	cam.environment=env
	for part in [
		["striker",0,3.54,1,.0,false],["runner",1,2.50,7,.92,true],
		["guard",1,3.87,5,0.,false],["rival",0,2.51,3,.0,false],
		["rescuer",0,2.69,7,0.,false],["ace",1,2.55,3,.0,false]]:
		var hero=Pose.new()
		stage.add_child(hero)
		hero.setup(part[1])
		hero.rotation.y=part[2]
		for mesh in hero.meshes.values():mesh.material_overlay=ink
		for i in 12:hero.pose(.032,.2,part[3],0,Vector3(0,0,-6),false,false,part[5],.15,false,false,false,part[4])
		await capture(part[0])
		hero.free()
	for id in ["snowman","frozen","orb0","pine","front/flag","front/tower","flats0"]:
		var prop=Kit.model(id,stage,Vector3.ZERO,-.28)
		var bounds=AABB()
		for mesh in prop.find_children("*","MeshInstance3D",true,false):
			var a=mesh.global_transform*mesh.get_aabb()
			bounds=a if !bounds.has_volume() else bounds.merge(a)
		var s=1.89/bounds.size[bounds.size.max_axis_index()]
		prop.scale*=s
		prop.position=Vector3(0,.93,0)-bounds.get_center()*s
		await capture(id.get_file())
		prop.free()
	vp.render_target_update_mode=SubViewport.UPDATE_DISABLED
	DirAccess.make_dir_recursive_absolute("res://Assets/modes")
	for i in 7:
		var poster=SubViewport.new()
		poster.size=Vector2i(320,408)*3 if i==3 else Vector2i(350,196)*3
		poster.render_target_update_mode=SubViewport.UPDATE_ALWAYS
		root.add_child(poster)
		var canvas=Poster.new()
		canvas.mode=3 if i==6 else i
		canvas.portrait=i==3
		canvas.art=sprites
		canvas.scale=Vector2.ONE*3
		poster.add_child(canvas)
		await RenderingServer.frame_post_draw
		var img=poster.get_texture().get_image()
		img.resize(poster.size.x*2/3,poster.size.y*2/3,Image.INTERPOLATE_LANCZOS)
		img.convert(Image.FORMAT_RGB8)
		img.save_png("res://Assets/modes/%s.png"%["battle","snowman","freeze","assault","league","mega","assault_wide"][i])
		poster.queue_free()
	quit()

func capture(id):
	await RenderingServer.frame_post_draw
	await RenderingServer.frame_post_draw
	var pic=vp.get_texture().get_image()
	var box=pic.get_used_rect()
	if !box.has_area():
		push_error(id+" missing")
		return
	sprites[id]=ImageTexture.create_from_image(pic.get_region(box))

class Poster extends Node2D:
	var mode:int
	var portrait:bool
	var art:Dictionary
	var rng=RandomNumberGenerator.new()
	var white=Color("f7fdff")
	var sky:Color
	var light:Color
	var horizon:float

	func sprite(id,x,y,h,degrees=0,tint=Color.WHITE,edge=false):
		var tex=art[id]
		var size=tex.get_size()*(float(h)/tex.get_height())
		draw_set_transform(Vector2(x,y),deg_to_rad(degrees))
		var r=Rect2(-size*.5,size)
		if edge:
			for i in 12:
				var off=Vector2.from_angle(i*PI/6.)*1.6
				draw_texture_rect(tex,Rect2(r.position+off,r.size),false,Color(8.,8.,8.,.85))
		draw_texture_rect(tex,r,false,tint)
		draw_set_transform(Vector2.ZERO)

	func burst(c,n,r):
		for i in n:
			var dir=Vector2.from_angle(i*TAU/n)
			var tangent=dir.orthogonal()*rng.randf_range(.02,.13)
			draw_colored_polygon([c,c+(dir+tangent)*r,c+(dir-tangent)*r],Color(1,1,1,rng.randf_range(.025,.16)))

	func ball(x,y,d,angle):
		draw_set_transform(Vector2(x,y),deg_to_rad(angle))
		for i in 9:
			var left=-rng.randf_range(1.25,2.48)*d
			var h=rng.randf_range(-.42,.42)*d
			var c=Color(1,1,1,.48)
			draw_polygon([Vector2(left,h*.45),Vector2(0,h),Vector2(0,h+d*.09)],[Color(1,1,1,0),c,c])
		draw_set_transform(Vector2.ZERO)
		sprite("orb0",x,y,d,angle,Color.WHITE,true)

	func ice(x,y,h,angle):
		draw_set_transform(Vector2(x,y),deg_to_rad(angle))
		var a=Vector2(0,-h)
		var b=Vector2(h*.18,-h*.64)
		var c=Vector2(-h*.17,-h*.78)
		var t=Vector2(h*.02,-h*.73)
		var end=Vector2(0,0)
		draw_colored_polygon([a,c,t,b],Color("d9ffff"))
		draw_colored_polygon([c,t,end],Color("7ef4ff"))
		draw_colored_polygon([t,b,end],Color("2d9be4"))
		draw_line(a,t,white,1.3,true)
		draw_set_transform(Vector2.ZERO)

	func _draw():
		rng.seed=341+mode
		sky=Color(["ac235b","028291","1250bd","1443a2","4b229c","18507b"][mode])
		light=Color(["ffca65","89ffcf","6deeff","8bddff","fa9fff","7df3ef"][mode])
		horizon=245. if portrait else 122.
		draw_polygon([Vector2.ZERO,Vector2(360,0),Vector2(360,horizon),Vector2(0,horizon)],[sky,sky,light,light])
		draw_rect(Rect2(0,horizon,360,200),light.lightened(.55))
		var center=Vector2(185,horizon*.65)
		draw_circle(center,horizon*.46,Color(1,1,1,.14))
		draw_circle(center,horizon*.405,Color(1,1,.9,.44))
		burst(center,18,390.)
		for i in 39:
			var a=Vector2(rng.randf_range(-70,390),rng.randf_range(0,horizon))
			var c=Color(1,1,1,rng.randf_range(.06,.32))
			draw_polygon([a,a+Vector2(110,-31),a+Vector2(-28,3)],[c,Color(1,1,1,0),c])
		for i in 8:
			var h=rng.randf_range(.54,.91)*horizon
			var key="flats0" if mode in [0,3,5] else ("tower" if i%3==0 else "pine")
			sprite(key,i*55-14,horizon-h*.25,h,-5,Color(.61,.71,.99,.58))
		draw_rect(Rect2(0,horizon*.34,355,horizon*.79),Color(sky,.16))
		for i in 8:
			var h=rng.randf_range(.34,.87)*horizon
			sprite("pine",i*58-23,horizon-h*.3,h,4,Color(.64,.74,1,.88))
		for j in 3:
			draw_set_transform(Vector2(160,horizon+44+j*18),-.067,Vector2(1,.19))
			draw_circle(Vector2.ZERO,275,white.lerp(sky,.1+j*.14))
			draw_set_transform(Vector2.ZERO)
		match mode:
			3 when !portrait:
				sprite("tower",212,91,97,5)
				sprite("flag",178,62,107,-6)
				sprite("ace",274,114,156,10,Color.WHITE,true)
				sprite("striker",98,146,209,-12,Color.WHITE,true)
				ball(183,109,20,188)
				ball(238,22,26,-32)
			3:
				sprite("tower",268,165,155,4)
				sprite("flag",213,114,156,-6)
				sprite("ace",255,230,193,10,Color.WHITE,true)
				ball(184,198,17,188)
				sprite("striker",122,248,382,-12,Color.WHITE,true)
				ball(279,109,48,-43)
				ball(11,315,75,154)
			0:
				sprite("guard",90,129,231,-10,Color.WHITE,true)
				sprite("rival",282,121,217,12,Color.WHITE,true)
				ball(177,70,26,-18)
				ball(227,117,18,174)
			1:
				sprite("flag",74,90,120,6)
				sprite("runner",261,96,173,-13,Color.WHITE,true)
				sprite("snowman",147,104,181,-10,Color.WHITE,true)
				ball(49,109,23,163)
			2:
				for i in 10:ice(111,175,rng.randf_range(98,181),i*12-52)
				sprite("frozen",118,93,155,-8,Color.WHITE,true)
				sprite("rescuer",265,119,189,-8,Color.WHITE,true)
				for i in 6:ice(105,175,rng.randf_range(54,91),i*12-40)
				ball(200,62,20,155)
			5:
				sprite("tower",180,102,108,0)
				sprite("striker",130,98,107,6,Color.WHITE,true)
				sprite("runner",225,97,100,-8,Color.WHITE,true)
				sprite("guard",38,130,194,-14,Color.WHITE,true)
				sprite("rival",304,121,195,9,Color.WHITE,true)
				ball(178,49,32,-32)
				ball(199,109,14,164)
			4:
				draw_set_transform(Vector2(176,122),-.082,Vector2(1,.21))
				draw_circle(Vector2.ZERO,146,Color("945eec"))
				for r in [140,132,90]:draw_arc(Vector2.ZERO,r,0,TAU,90,Color("fbf6ff"),4.,true)
				draw_set_transform(Vector2.ZERO)
				sprite("flag",172,75,107)
				sprite("striker",83,95,148,5,Color.WHITE,true)
				sprite("ace",279,82,132,-10,Color.WHITE,true)
				ball(139,77,14,-15)
				ball(214,87,11,163)
		for j in (230 if mode==3 else 90):
			var p=Vector2(rng.randf_range(0,350),rng.randf_range(0,horizon*1.43))
			var r=rng.randf_range(.35,1.4)
			draw_circle(p,r,Color(1,1,1,rng.randf_range(.42,1.)))
			if j%14==0:
				draw_line(p-Vector2(0,4*r),p+Vector2(0,4*r),white,r,true)
				draw_line(p-Vector2(3*r,0),p+Vector2(3*r,0),white,r,true)
