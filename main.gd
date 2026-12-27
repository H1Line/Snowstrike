extends "res://MatchManager/match.gd"
var view
var ui
var audio
var prefs=preload("res://UI/preferences.gd").new()
var settings=prefs.values
var frames=0

func _ready():
	if OS.get_environment("ROOM_POOL")=="1" and !OS.get_cmdline_user_args().has("--room"):
		Engine.max_fps=20
		add_child(preload("res://Networking/room_pool.gd").new())
		return
	get_tree().auto_accept_quit=false
	var args=OS.get_cmdline_user_args()
	if !OS.has_feature("dedicated_server") and !args.has("--server"):
		var testing=OS.has_feature("editor") and (args.has("--volatile") or has_meta("preview") or args.has("--demo"))
		if !testing:
			accounts=preload("res://Networking/accounts.gd").new()
			add_child(accounts)
			net.career.remote=true
		else:net.career.open("")
		practice=testing and (has_meta("preview") or args.has("--demo"))
	super()
	if DisplayServer.get_name()=="headless":
		if args.has("--boot-test") and args.has("--boot-ready") and accounts and arena and net.is_inside_tree():
			boot_ready()
			get_tree().quit()
		return
	prefs.apply(self)
	audio=preload("res://Audio/mixer.gd").new()
	add_child(audio)
	feedback.connect(audio.event)
	view=preload("res://Player/view.gd").new()
	add_child(view)
	view.setup(self)
	var layer=CanvasLayer.new()
	add_child(layer)
	ui=preload("res://UI/interface.gd").new()
	layer.add_child(ui)
	ui.setup(self)
	if accounts:
		accounts.setup(self)
		if args.has("--boot-ready"):
			await RenderingServer.frame_post_draw
			boot_ready()
		return
	var page=option("--page","")
	if page!="":ui.show_page(page)
	if OS.get_cmdline_user_args().has("--demo"):
		chosen_map=clampi(int(option("--map","0")),0,3)
		chosen_mode=clampi(int(option("--mode","0")),0,5)
		bot_count=5
		host(28998,false)
func boot_ready():
	var boot_id=option("--boot-ready","")
	if boot_id.length()==24 and boot_id.is_valid_hex_number(false):
		var receipt=FileAccess.open("user://updates/"+boot_id+".ready",FileAccess.WRITE)
		if receipt:receipt.close()

func offline_pause():
	return ui!=null and !net.online and phase=="play" and ui.screen in ["pause","controls","settings","admin"]

func _physics_process(dt):
	if offline_pause():return
	super(dt)
	if view:
		view.trace_throw()
		view.highlight_wire()
		view.track_names()
		if arena.index==5:
			var timber=arena.level.timber
			var p=players.get(net.local)
			if p and p.hp>0 and phase=="play" and ui.active and !ui.radial and Input.is_physical_key_pressed(KEY_G):
				timber.select(timber.aim(p.eye(),Vector3.FORWARD.rotated(Vector3.RIGHT,local_cmd[3]).rotated(Vector3.UP,local_cmd[2])))
			else:timber.select([])

func capture(p):
	if ui and !probe:
		prefs.sample(local_cmd,!ui.active or p.hp<=0)
		if ui.fire_pressed and !(local_cmd[4]&16):local_cmd[4]|=16|p.TAP
		ui.fire_pressed=false
		if ui.active and p.hp>0:local_cmd[4]|=ui.tapped_flags
		ui.tapped_flags=0
		if !prefs.held(10):ui.grabbed_wire=false
		var use_tap=ui.use_pressed and ui.active and p.hp>0 and !ui.radial
		if use_tap and local_cmd[6]==0:
			local_cmd[6]=1
		ui.use_pressed=false
		# Buffer the input locally, sending the usual GRAB command only on a valid aim.
		# A tap used at a switch must never turn into a delayed ride.
		if use_tap and local_cmd[6]==1:ui.wire_tap_ticks=11
		if !ui.active or ui.radial or p.hp<=0 or !arena.level or rules.prep>0 or rules.inter>0:
			ui.wire_tap_ticks=0
		if ui.grabbed_wire or p.motion.transit.active>=0:
			ui.wire_tap_ticks=0
			if local_cmd[6]==1:local_cmd[6]=0
		elif ui.wire_tap_ticks>0:
			if !prefs.held(10):ui.wire_tap_ticks-=1
			if local_cmd[6]>1:
				ui.wire_tap_ticks=0
			elif !p.motion.transit.aimed_wire(p,local_cmd[2],local_cmd[3],view.wire_outline.visible).is_empty():
				ui.wire_tap_ticks=0
				ui.grabbed_wire=true
				local_cmd[4]|=p.motion.transit.GRAB
				local_cmd[6]=0
			elif arena.level.device_at(p.position):
				ui.wire_tap_ticks=0
		var editing=rules.mode==rules.MEGA and phase=="play" and Input.is_physical_key_pressed(KEY_G)
		if ui.build_action>=0:
			if net.server:build_requested(p.uid,serial,ui.build_action,local_cmd[2],local_cmd[3])
			else:net.build.rpc_id(1,serial,ui.build_action,local_cmd[2],local_cmd[3])
			ui.build_action=-1
		if editing or ui.delivery.placing or !ui.active or p.hp<=0 or ui.suppress_click or ui.radial:
			local_cmd[4]=(local_cmd[4]& ~(16|p.TAP))|128
	return super(p)
func _process(dt):
	super(dt)
	if !view:return
	if !offline_pause():view.update(dt)
	frames+=1
	var path=option("--shot","")
	if path!="" and frames==int(option("--frame","30")):
		await RenderingServer.frame_post_draw
		get_viewport().get_texture().get_image().save_png(path)
		shutdown()
var exiting=false
func _notification(what):
	if what==NOTIFICATION_WM_CLOSE_REQUEST:shutdown()

func shutdown():
	if exiting:return
	exiting=true
	net.close()
	phase="menu"
	set_process(false)
	set_physics_process(false)
	if ui:
		ui.set_process_input(false)
		ui.hide()
	if audio:audio.queue_free()
	await get_tree().create_timer(.2).timeout
	get_tree().quit()
