extends SceneTree
var g
var fails=0
func _initialize():
	run.call_deferred()

func check(ok,label):
	if !ok:fails+=1
	print("PASS " if ok else "FAIL ",label)
func click(key,move_after=false):
	await process_frame
	await RenderingServer.frame_post_draw
	var i=g.ui.rows.find(key)
	if i<0:
		check(false,key+" on "+g.ui.screen+" "+str(g.ui.rows))
		return
	var e=InputEventMouseButton.new()
	e.position=g.ui.zones[i].get_center()
	e.button_index=1
	e.pressed=true
	g.ui._input(e)
	if move_after:
		var motion=InputEventMouseMotion.new()
		motion.position=e.position-Vector2.RIGHT
		g.ui._input(motion)
	await process_frame
	await RenderingServer.frame_post_draw

func slider_event(point,pressed):
	var event=InputEventMouseButton.new()
	event.button_index=MOUSE_BUTTON_LEFT
	event.position=point
	event.pressed=pressed
	g.ui._input(event)

func test_slider(key,low,high,middle):
	var ui=g.ui
	var row=ui.zones[ui.rows.find(key)]
	var track=ui.slider_track(row)
	var before=g.settings[key]
	slider_event(track.get_center(),true)
	check(ui.dragging_slider and is_equal_approx(g.settings[key],middle),key+" click")
	await RenderingServer.frame_post_draw
	var motion=InputEventMouseMotion.new()
	motion.position=row.end+Vector2(70,80)
	ui._input(motion)
	check(g.settings[key]==high and ui.rows[ui.idx]==key,key+" drag across rows")
	motion.position=row.position-Vector2(50,60)
	ui._input(motion)
	check(is_equal_approx(g.settings[key],low),key+" clamp left")
	if key=="volume":check(db_to_linear(AudioServer.get_bus_volume_db(0))<.001,"live mute")
	var restore=track.get_center()
	restore.x=track.position.x+track.size.x*inverse_lerp(low,high,before)
	slider_event(restore,false)
	ui._input(motion)
	check(!ui.dragging_slider and is_equal_approx(g.settings[key],before),key+" release")
	if key=="volume":check(is_equal_approx(db_to_linear(AudioServer.get_bus_volume_db(0)),before/100.),"live volume")

func press(k,down=true):
	var e=InputEventKey.new()
	e.keycode=k
	e.physical_keycode=k
	e.pressed=down
	g.ui._input(e)
	await process_frame

func hold(k,down):
	var event=InputEventKey.new()
	event.keycode=k
	event.physical_keycode=k
	event.pressed=down
	Input.parse_input_event(event)

func run():
	if !OS.get_cmdline_user_args().has("--volatile"):
		quit(2)
		return
	g=preload("res://main.tscn").instantiate()
	root.add_child(g)
	check(g.ui.font.base_font==g.ui.INTER and g.ui.heavy.base_font==g.ui.INTER,"bundled UI font")
	for glyph in "АБВГДЕЁЖЗИЙКЛМНОПРСТУФХЦЧШЩЪЫЬЭЮЯабвгдеёжзийклмнопрстуфхцчшщъыьэюя0123456789°×∞→★✓":
		if !g.ui.INTER.has_char(glyph.unicode_at(0)):check(false,"missing UI glyph "+glyph)
	# Never depend on the public server in a UI test.
	g.match_target="127.0.0.1:32787"
	await process_frame
	check(DisplayServer.window_get_mode()==DisplayServer.WINDOW_MODE_FULLSCREEN,"fullscreen default")
	await click("settings",true)
	await RenderingServer.frame_post_draw
	check(g.ui.screen=="settings" and g.ui.idx==0,"ignore motion over old menu")
	var promo=g.ui.promo
	promo.grab_focus()
	for c in "ab Ж.8/9":
		var e=InputEventKey.new()
		e.pressed=true
		e.unicode=c.unicode_at(0)
		e.keycode=c.to_upper().unicode_at(0)
		root.push_input(e,true)
		await process_frame
	check(promo.text=="AB89" and !g.settings.has("promo"),"promo input accepts only uppercase Latin and digits")
	promo.release_focus()
	await test_slider("fov",55.,110.,83.)
	await test_slider("sensitivity",.2,9.,4.6)
	await test_slider("volume",0.,100.,50.)
	var track=g.ui.slider_track(g.ui.zones[g.ui.rows.find("volume")])
	slider_event(track.get_center(),true)
	g.ui._notification(Node.NOTIFICATION_APPLICATION_FOCUS_OUT)
	check(!g.ui.dragging_slider,"stop dragging on loss of focus")
	var point=track.position+Vector2(track.size.x*.7,4)
	slider_event(point,true)
	slider_event(point,false)
	check(g.settings.volume==70,"click without dragging after focus change")
	await click("screen")
	check(!g.settings.screen and DisplayServer.window_get_mode()==DisplayServer.WINDOW_MODE_WINDOWED,"windowed")
	await click("screen")
	check(g.settings.screen and DisplayServer.window_get_mode()==DisplayServer.WINDOW_MODE_FULLSCREEN,"restore fullscreen")
	var old=g.settings.bob
	await click("bob")
	check(g.settings.bob!=old,"camera settings")
	check(!g.ui.rows.has("retro") and g.get_viewport().scaling_3d_scale==1.,"native resolution without filter")
	await click("controls")
	check(!promo.visible and promo.text=="","clear promo on leaving settings")
	check(g.prefs.keys[7]==KEY_ALT,"Alt is default dash")
	await click("key7")
	await press(KEY_L)
	check(g.prefs.keys[7]==KEY_L,"binding")
	await click("key7")
	await press(KEY_ALT)
	await click("back",true)
	await click("back")
	check(g.ui.screen=="home","settings done")
	await click("matches")
	var host=preload("res://Networking/session.gd").new()
	host.name="QueueTest"
	set_multiplayer(SceneMultiplayer.new(),NodePath("/root/QueueTest"))
	root.add_child(host)
	host.matchmaking=true
	check(host.open(true,"",32787,true),"local status server")
	var status=g.ui.play_menu.status
	status.next_check=0
	for i in 120:
		await process_frame
		if g.ui.rows.has("queue"):break
	check(g.ui.rows.has("queue") and g.ui.rows[g.ui.idx]=="create","enable queue without moving focus")
	host.close()
	host.queue_free()
	status.next_check=0
	await process_frame
	status.deadline=Time.get_ticks_msec()
	await process_frame
	await RenderingServer.frame_post_draw
	check(!g.ui.rows.has("queue") and g.ui.rows[g.ui.idx]=="create","disable queue without moving focus")
	await click("connect")
	check(g.ui.rows.has("code") and g.ui.rows.has("team") and !g.ui.rows.has("ip"),"join by code and color")
	g.ui.code="foo120"
	await click("begin")
	check(g.phase=="menu" and g.msg!="","reject zero in code")
	await click("back")
	await click("create")
	check(g.ui.rows.has("team"),"private assault side selector")
	await click("bots")
	g.host(32789,true)
	check(g.phase=="lobby" and g.net.online and g.ui.active and g.can_start(),"interactive warmup")
	await press(KEY_ESCAPE)
	check(g.ui.screen=="lobby" and !g.ui.active,"Esc opens host menu")
	await click("settings")
	await click("back")
	check(g.ui.screen=="lobby","return to warmup menu")
	await press(KEY_ESCAPE)
	check(g.ui.active and g.phase=="lobby","Esc resumes warmup")
	await press(KEY_ESCAPE)
	await click("internet")
	check(g.ui.confirm_internet and !g.net.internet.worker.is_started(),"no UPnP without confirmation")
	await click("cancel_web")
	await click("start_match")
	check(g.phase=="play" and g.players.size()==2 and g.rules.prep>0 and g.ui.active,"start")
	g.rules.prep=0
	var p=g.players[1]
	await process_frame
	var palm=g.view.hand.right.get_node("Mittens")
	check(palm.material_override.get_shader_parameter("wash")==g.view.hero.meshes.Mittens.material_override.get_shader_parameter("wash"),"same mitten pigment in both views")
	check(g.view.hero.meshes.size()==6,"single outfit rig")
	await press(KEY_3)
	await press(KEY_F)
	await create_timer(.14).timeout
	check(p.slot==7 and p.kind==0,"locked slots and no remote snow cycling")
	await press(KEY_R)
	check(p.refill==0,"wait for key release")
	await press(KEY_R,false)
	await create_timer(.08).timeout
	check(p.refill==0 and is_inf(p.available()),"tap ignored for hands")
	p.kinds=[1]
	p.bag[1]=7
	var left=g.tick
	await press(KEY_R)
	await create_timer(.31).timeout
	check(g.ui.radial and g.tick>left and g.rules.time==0 and p.refill==0,"live radial")
	var e=InputEventMouseMotion.new()
	e.relative=Vector2(5,5)
	g.ui._input(e)
	check(g.ui.choice==-1,"no choice in dead zone")
	e.relative=Vector2(63,-73)
	g.ui._input(e)
	check(g.ui.choice==0,"top right half selects basic")
	e.relative=Vector2(-165,165)
	g.ui._input(e)
	check(g.ui.choice==1,"bottom left half selects equipped ice")
	await process_frame
	await RenderingServer.frame_post_draw
	root.get_texture().get_image().save_png(ProjectSettings.globalize_path("res://Tools/out/radial.png"))
	await press(KEY_R,false)
	await create_timer(.08).timeout
	check(!g.ui.radial and p.refill==0 and p.kind==1,"select on release without reloading")
	check(p.kind==1 and p.available()==7,"finite ice")
	p.configure([[1,9,10],[1]])
	g.spawn(p)
	for i in 5:
		await press(KEY_1+i)
		await create_timer(.07).timeout
		check(p.slot==p.owned[i],"slot "+str(i))
	await press(KEY_3)
	await create_timer(.07).timeout
	p.stock[p.slot]=1
	await press(KEY_R)
	await press(KEY_R,false)
	await create_timer(.08).timeout
	check(p.refill>0,"tap reloads snow launcher")
	var line=g.arena.level.lines[0]
	p.spawn(line.points()[0]+Vector3.UP*.1,0)
	await create_timer(.2).timeout
	var tap=InputEventKey.new()
	tap.keycode=KEY_E
	tap.physical_keycode=KEY_E
	tap.pressed=true
	g.ui._input(tap)
	tap.pressed=false
	g.ui._input(tap)
	await create_timer(.1).timeout
	check(p.motion.transit.active==0,"zipline with E tapped between ticks")
	p.spawn(line.points()[0]+Vector3(2.95,.1,-.7),0)
	g.local_cmd[3]=-.6
	await create_timer(.25).timeout
	check(!g.view.wire_outline.visible,"wire not targeted")
	var cable=line.cable()
	var look=(cable[0].lerp(cable[1],.13)-p.eye()).normalized()
	g.local_cmd[2]=atan2(-look.x,-look.z)
	g.local_cmd[3]=asin(look.y)
	await create_timer(.2).timeout
	check(g.view.wire_outline.visible and p.motion.transit.near_line(p.position)<0,"white outline away from post")
	await RenderingServer.frame_post_draw
	root.get_texture().get_image().save_png(ProjectSettings.globalize_path("res://Tools/out/wire.png"))
	tap.keycode=KEY_F
	tap.physical_keycode=KEY_F
	tap.pressed=true
	g.ui._input(tap)
	tap.pressed=false
	g.ui._input(tap)
	await create_timer(.1).timeout
	check(p.motion.transit.active==0 and !g.view.wire_outline.visible,"F boards targeted wire")
	p.spawn(line.points()[0]+Vector3(2.95,.1,-.7),0)
	g.local_cmd[3]=-.6
	await create_timer(.2).timeout
	tap.pressed=true
	g.ui._input(tap)
	tap.pressed=false
	g.ui._input(tap)
	await physics_frame
	await physics_frame
	check(p.motion.transit.active<0 and g.ui.wire_tap_ticks>0,"early F buffered off target")
	look=(cable[0].lerp(cable[1],.13)-p.eye()).normalized()
	g.local_cmd[2]=atan2(-look.x,-look.z)
	g.local_cmd[3]=asin(look.y)+.027
	await create_timer(.1).timeout
	check(p.motion.transit.active==0 and g.ui.wire_tap_ticks==0,"early F grabs on crossing")
	var mid=cable[0].lerp(cable[1],.5)
	p.spawn(Vector3(mid.x,.04,mid.z+9.),0)
	g.local_cmd[2]=0.
	g.local_cmd[3]=atan2(mid.y-1.57,3.)
	await create_timer(.14).timeout
	hold(KEY_W,true)
	hold(KEY_SHIFT,true)
	for i in 12:await physics_frame
	check(p.velocity.z < -7. and !g.view.wire_outline.visible,"sprint before wire comes into aim")
	hold(KEY_F,true)
	for i in 60:
		await physics_frame
		if p.motion.transit.active>=0:break
	check(p.motion.transit.active==0 and p.position.z<mid.z+4.5,"held F catches cable during sprint")
	hold(KEY_F,false)
	for i in 145:
		await physics_frame
		if p.motion.transit.active<0:break
	check(p.motion.transit.active<0 and p.velocity.z < -7.,"continue sprint at exit")
	hold(KEY_SHIFT,false)
	hold(KEY_W,false)
	await physics_frame
	p.spawn(line.points()[0]+Vector3.UP*2,0)
	tap.keycode=KEY_ALT
	tap.physical_keycode=KEY_ALT
	tap.pressed=true
	g.ui._input(tap)
	tap.pressed=false
	g.ui._input(tap)
	await create_timer(.08).timeout
	check(!p.motion.air_dash and p.velocity.dot(Vector3.FORWARD.rotated(Vector3.UP,p.yaw))>8,"Alt tap between ticks")
	await press(KEY_ESCAPE)
	await click("again")
	check(g.serial==2 and g.players.size()==2,"manual restart")
	g.rules.assault.finish(g.rules,0)
	await create_timer(.1).timeout
	check(g.phase=="end","network results")
	check(g.net.career.cases==1,"one case after a completed match")
	g.remaining=.01
	await create_timer(.2).timeout
	check(g.phase=="lobby" and g.serial==2 and g.can_start() and g.players.size()==1,"next match also requires host")
	if g.ui.active:await press(KEY_ESCAPE)
	check(g.ui.screen=="lobby","return to host menu")
	await click("leave")
	check(g.phase=="menu" and !g.net.online,"return from LAN")
	await click("matches")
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
	check(g.net.career.cases==1,"practice awards no cases")
	await click("leave")
	check(g.ui.rows.has("matches") and g.ui.rows.has("modes"),"separate mode and play buttons")
	await click("modes")
	await click("pick/2")
	check(g.ui.screen=="home" and g.ui.play_menu.selected==2,"mode selection returns to home")
	await click("matches")
	await click("create")
	check(g.chosen_mode==2 and g.chosen_map==1,"private lobby defaults to selected mode")
	await press(KEY_ESCAPE)
	await click("modes")
	await click("pick/3")
	check(g.ui.screen=="matches","switching mode from Play returns to Play")
	var lobby=preload("res://Lobby/lobby.gd")
	g.chosen_mode=3
	g.bot_count=0
	check(lobby.rows(g,"create").any(func(row):return row[2]=="team"),"private match side selector")
	check(lobby.rows(g,"create").any(func(row):return row[2]=="bots" and row[1]=="Выкл."),"private match bots disabled at zero")
	check(lobby.rows(g,"connect").any(func(row):return row[2]=="team"),"private match client side selector")
	g.settings.team=1
	await click("quick")
	check(g.phase=="play" and g.players.size()==10 and g.arena.index==4,"quick start")
	await press(KEY_ESCAPE)
	await click("settings")
	var fov=g.settings.fov
	await press(KEY_LEFT)
	check(g.settings.fov==fov-1.,"paused settings keyboard")
	await press(KEY_RIGHT)
	await click("back")
	check(g.ui.screen=="pause" and g.settings.fov==fov,"return to pause")
	await click("resume")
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
	g.net.career.finish(15,true)
	await click("slot/1")
	await RenderingServer.frame_post_draw
	check(g.ui.screen=="loadout" and g.ui.rows.has("snow/0"),"home mitten opens wheel editor")
	await click("gear")
	await click("use_gun")
	await click("use_gun")
	await click("gadgets")
	await click("use_gadget")
	await click("loadout")
	await click("slot/5")
	await click("remove")
	check(g.net.career.gadget==-1,"remove gadget")
	await click("pick/10")
	await click("slot/3")
	await click("remove")
	await click("pick/0")
	await click("slot/1")
	check(g.ui.rows.has("snow/0") and g.net.career.kit()[0]==[0,10],"fixed picker and hand editor")
	await click("craft")
	g.net.career.ice+=4
	await click("open_case")
	await click("skip")
	await click("close")
	await click("craft_now")
	await click("use_snow")
	await click("snow/3")
	await click("craft")
	await click("craft_now")
	await click("use_snow")
	await click("kinds")
	await click("earlier")
	check(g.net.career.kinds==[3,1],"wheel order via gear")
	await click("use_snow")
	check(g.net.career.kinds==[1],"wheel contracts when unequipping")
	await click("home")
	await click("matches")
	await click("quick")
	var player=g.players[g.net.local]
	check(player.owned==[7,0,13,10] and player.bag[1]==16,"selected launcher and crafted ice in next match")
	g.leave()
	g.queue_free()
	await create_timer(.3).timeout
	print("FAILURES ",fails)
	quit(fails)
