extends SceneTree
var g
var failures=0
func _initialize():run.call_deferred()

func check(ok,label):
	if !ok:failures+=1
	print("PASS " if ok else "FAIL ",label)

func key(code,mods=false):
	var e=InputEventKey.new()
	e.pressed=true
	e.keycode=code
	e.physical_keycode=code
	e.ctrl_pressed=mods
	e.shift_pressed=mods
	g.ui._input(e)

func combo():
	key(KEY_F12,true)
	key(KEY_9)
	key(KEY_8)

func click(action):
	await process_frame
	await RenderingServer.frame_post_draw
	var i=g.ui.rows.find(action)
	check(i>=0,"button "+action)
	if i<0:return
	var e=InputEventMouseButton.new()
	e.position=g.ui.zones[i].get_center()
	e.pressed=true
	e.button_index=1
	g.ui._input(e)

func run():
	if !OS.get_cmdline_user_args().has("--volatile"):
		quit(2)
		return
	g=preload("res://main.tscn").instantiate()
	root.add_child(g)
	g.chosen_mode=3
	g.bot_count=8
	g.host(39881,true)
	g.joined(2,"Гость",1)
	await process_frame
	g.leader=2
	combo()
	check(g.ui.screen=="play","guest cannot open")
	g.leader=1
	key(KEY_F12,true)
	key(KEY_8)
	check(g.ui.screen=="play","wrong sequence")
	combo()
	check(g.ui.screen=="admin","leader opens panel")
	await click("profile")
	var profile=g.net.career
	g.leader=2
	g.ui.admin.choose(g.ui,"give/0")
	check(profile.fahrenheit==0,"lost host rights block grants")
	g.leader=1
	await click("amount/0")
	key(KEY_2)
	key(KEY_5)
	key(KEY_1)
	key(KEY_BACKSPACE)
	key(KEY_0)
	await click("give/0")
	await click("give/1")
	await click("amount/2")
	key(KEY_0)
	await click("give/2")
	check(profile.cases==0,"zero grant rejected")
	await click("amount/2")
	key(KEY_KP_3)
	await click("give/2")
	check(profile.cases==3 and profile.fahrenheit==250 and profile.ice==10,"custom and default amounts")
	await process_frame
	await RenderingServer.frame_post_draw
	if OS.get_cmdline_user_args().has("--capture"):root.get_texture().get_image().save_png("res://Tools/out/admin_profile.png")
	await click("unlock")
	await click("cancel")
	check(!profile.all_unlocked() and g.ui.admin.profile_open,"cancel unlock")
	await click("unlock")
	await click("apply")
	check(profile.all_unlocked() and profile.kit()==[[],[]] and g.players[1].owned==[7,13],"unlock all without equipping")
	key(KEY_ESCAPE)
	check(g.ui.screen=="admin" and !g.ui.admin.profile_open,"return to roster")
	await click("start")
	check(g.phase=="play" and g.ui.active and g.players.size()==10,"start via panel")
	g.admin_requested(2,g.serial,"kick",1)
	g.admin_requested(2,g.serial,"warmup",0)
	g.admin_requested(2,g.serial,"kick",-1)
	g.admin_requested(1,g.serial-1,"kick",2)
	g.admin_requested(1,g.serial,"kick",1)
	check(g.phase=="play" and g.players.size()==10,"server rejects guest, stale and self actions")
	combo()
	await process_frame
	await RenderingServer.frame_post_draw
	if OS.get_cmdline_user_args().has("--capture"):root.get_texture().get_image().save_png("res://Tools/out/admin_preview.png")
	await click("kick/2")
	key(KEY_ESCAPE)
	check(g.players.has(2) and g.ui.screen=="admin","cancel kick")
	await click("kick/2")
	await click("apply")
	check(!g.players.has(2) and g.players.size()==9,"kick confirmed")
	await click("warmup")
	await click("apply")
	check(g.phase=="lobby" and g.players.size()==1 and g.ui.active,"warmup and clear bots")
	combo()
	key(KEY_ESCAPE)
	check(g.ui.active,"close on escape")
	g.leave()
	g.queue_free()
	await process_frame
	quit(failures)
