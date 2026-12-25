extends SceneTree
var g
var fails=0
func _initialize():
	run.call_deferred()

func check(ok,label):
	if !ok:fails+=1
	print("PASS " if ok else "FAIL ",label)
func click(key):
	await process_frame
	await RenderingServer.frame_post_draw
	var i=g.ui.rows.find(key)
	if i<0:
		check(false,key)
		return
	var e=InputEventMouseButton.new()
	e.position=g.ui.zones[i].get_center()
	e.button_index=1
	e.pressed=true
	g.ui._input(e)
	await process_frame

func press(k,down=true):
	var e=InputEventKey.new()
	e.keycode=k
	e.physical_keycode=k
	e.pressed=down
	g.ui._input(e)
	await process_frame

func run():
	if !OS.get_cmdline_user_args().has("--volatile"):
		quit(2)
		return
	g=preload("res://main.tscn").instantiate()
	root.add_child(g)
	await process_frame
	check(DisplayServer.window_get_mode()==DisplayServer.WINDOW_MODE_FULLSCREEN,"fullscreen default")
	await click("settings")
	var old=g.settings.bob
	await click("bob")
	check(g.settings.bob!=old,"camera settings")
	await click("retro")
	check(g.arena.Kit.retro and g.get_viewport().scaling_3d_scale<1.,"PS1 on")
	await click("retro")
	check(!g.arena.Kit.retro and !g.arena.sky.get_shader_parameter("retro") and g.get_viewport().scaling_3d_scale==1.,"PS1 off")
	await click("controls")
	await click("key7")
	await press(KEY_L)
	check(g.prefs.keys[7]==KEY_L,"binding")
	await press(KEY_ESCAPE)
	await press(KEY_ESCAPE)
	await click("connect")
	g.settings.ip="127.0.0.1:32789"
	await click("begin")
	check(g.phase=="joining" and g.net.port==32789 and g.settings.ip=="127.0.0.1","paste address and port")
	g.net.deadline=Time.get_ticks_msec()
	await process_frame
	await process_frame
	check(g.ui.screen=="connect" and g.msg!="","retry page on timeout")
	await click("begin")
	await click("leave")
	check(g.ui.screen=="home" and !g.net.online,"cancel retry")
	g.settings.port="32789"
	await click("create")
	check(!g.ui.rows.has("team"),"no side selector in assault")
	await click("bots")
	await click("begin")
	check(g.phase=="lobby" and g.net.online,"lobby")
	await click("internet")
	check(g.ui.confirm_internet and !g.net.internet.worker.is_started(),"no UPnP without confirmation")
	await click("cancel_web")
	await click("again")
	check(g.phase=="play" and g.players.size()==2,"start")
	var p=g.players[1]
	await process_frame
	var palm=g.view.hand.right.get_child(0)
	check(palm.mesh==g.view.hero.meshes.PalmR.mesh,"same mitten mesh in both views")
	check(g.view.hero.meshes.size()==17,"single outfit rig")
	await press(KEY_3)
	await press(KEY_F)
	await create_timer(.14).timeout
	check(p.slot==7 and p.kind==0,"locked slots and no remote snow cycling")
	g.rules.prep=0
	await press(KEY_R)
	check(p.refill==0,"wait for key release")
	await press(KEY_R,false)
	await create_timer(.08).timeout
	check(p.refill==0 and p.available()==p.bag[0],"tap ignored for hands")
	p.bag[1]=7
	var left=g.tick
	await press(KEY_R)
	await create_timer(.31).timeout
	check(g.ui.radial and g.tick>left and g.rules.time==0 and p.refill==0,"live radial")
	var e=InputEventMouseMotion.new()
	e.relative=Vector2.DOWN*90
	g.ui._input(e)
	check(g.ui.choice==-1,"unavailable")
	e.relative=Vector2(88,-143)
	g.ui._input(e)
	await process_frame
	await RenderingServer.frame_post_draw
	root.get_texture().get_image().save_png(ProjectSettings.globalize_path("res://Tools/out/radial.png"))
	await press(KEY_R,false)
	await create_timer(.08).timeout
	check(!g.ui.radial and p.refill==0 and p.kind==1,"select on release without reloading")
	check(p.kind==1 and p.available()==7,"finite ice")
	p.owned=[7,0,1]
	for i in 3:
		await press(KEY_1+i)
		await create_timer(.07).timeout
		check(p.slot==p.owned[i],"slot "+str(i))
	p.stock[p.slot]=1
	await press(KEY_R)
	await press(KEY_R,false)
	await create_timer(.08).timeout
	check(p.refill>0,"tap reloads snow launcher")
	await press(KEY_ESCAPE)
	await click("again")
	check(g.serial==2 and g.players.size()==2,"manual restart")
	await press(KEY_ESCAPE)
	await click("leave")
	check(g.phase=="menu" and !g.net.online,"return from LAN")
	await click("practice")
	await click("begin")
	check(g.phase=="play" and g.arena.index==3,"practice")
	await press(KEY_ESCAPE)
	var frozen=g.rules.time
	await create_timer(.11).timeout
	check(frozen==g.rules.time,"offline pause")
	await press(KEY_ESCAPE)
	g.rules.time=.05
	await create_timer(.3).timeout
	check(g.phase=="end","results")
	await click("leave")
	check(g.ui.rows.has("quick") and !g.ui.rows.has("defend"),"single play button")
	g.settings.team=1
	await click("quick")
	check(g.phase=="play" and g.players.size()==10 and g.arena.index==4,"quick start")
	check(g.net.team==-1 and g.settings.team==1,"quick ignores saved blue team")
	check(g.players.values().filter(func(player):return player.team==0).size()==5,"balanced quick start")
	g.rules.prep=0
	await create_timer(3).timeout
	for id in g.view.balls:
		if g.snow.balls.has(id):
			var path=g.view.balls[id].scene_file_path
			check(path.ends_with("orb"+str(g.snow.balls[id][3])+".glb"),"projectile palette")
	g.leave()
	await process_frame
	await RenderingServer.frame_post_draw
	g.queue_free()
	await create_timer(.3).timeout
	print("FAILURES ",fails)
	quit(fails)
