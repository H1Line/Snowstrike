extends "res://MatchManager/match.gd"
var view
var ui
var audio
var prefs=preload("res://UI/preferences.gd").new()
var settings=prefs.values
var frames=0
func _ready():
	get_tree().auto_accept_quit=false
	prefs.read()
	super()
	if DisplayServer.get_name()=="headless":return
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
	var page=option("--page","")
	if page!="":ui.show_page(page)
	if OS.get_cmdline_user_args().has("--demo"):
		chosen_map=clampi(int(option("--map","0")),0,3)
		chosen_mode=clampi(int(option("--mode","0")),0,4)
		bot_count=5
		host(28998,false)
func offline_pause():
	return ui!=null and !net.online and phase=="play" and ui.screen in ["pause","controls","settings"]

func _physics_process(dt):
	if offline_pause():return
	super(dt)
	if view:view.trace_throw()

func capture(p):
	if ui and !probe:
		prefs.sample(local_cmd,!ui.active or p.hp<=0)
		if ui.fire_pressed:local_cmd[4]|=16
		ui.fire_pressed=false
		if !ui.active or p.hp<=0 or ui.suppress_click or ui.radial:
			local_cmd[4]=(local_cmd[4]& ~16)|128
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
