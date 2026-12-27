extends "res://Networking/account_rpc.gd"

const SESSION="user://session.token"
var g
var token=""
var login_name=""
var busy=false
var solo=false
var prefs_dirty=false
var sync_after=0
var refresh_pending=false
var refresh_after=0
var ready_for_play=false
var want_reward=false
var launch_pending=true

func setup(game):
	g=game
	g.prefs.cloud=self
	g.feedback.connect(func(d):
		if d[0]=="reward":
			want_reward=true
			refresh_pending=true)
	g.changed.connect(func():
		if g.phase=="menu" and ready_for_play:refresh_pending=true)
	g.ui.show_page("account")
	if FileAccess.file_exists(SESSION):
		token=FileAccess.get_file_as_string(SESSION).strip_edges()
		if token.length()==64:run("profile")

func _process(_dt):
	if !ready_for_play or busy:return
	if refresh_pending and Time.get_ticks_msec()>=refresh_after:
		refresh_pending=false
		run("profile")
	elif prefs_dirty and Time.get_ticks_msec()>=sync_after:
		prefs_dirty=false
		var values=g.settings.duplicate()
		values.keys=g.prefs.keys
		run("settings",{"settings":values})

func changed_settings():
	if !ready_for_play:return
	prefs_dirty=true
	sync_after=Time.get_ticks_msec()+400

func restore_settings(values):
	for k in ["fx","bob","screen"]:
		g.settings[k]=values.get(k,true) if values.get(k,true) is bool else true
	var limits={"fov":[55,110,77],"sensitivity":[.2,9.,2.4],"volume":[0,100,70],"mode":[0,g.Matchmaking.ARENAS.size()-1,3],"team":[-1,1,-1]}
	for k in limits:
		var bounds=limits[k]
		var v=values.get(k,bounds[2])
		if !(v is float or v is int):v=bounds[2]
		v=clampf(v,bounds[0],bounds[1])
		g.settings[k]=v if k in ["fov","sensitivity"] else int(v)
	var keys=values.get("keys",[])
	if keys is Array and keys.size()==14 and keys.all(func(v):return v is float and v>=0 and v<=0x1ffffff):
		g.prefs.keys=keys.map(func(v):return int(v))
	else:g.prefs.keys=preload("res://UI/preferences.gd").new().keys
	g.settings.nick=login_name
	g.ui.play_menu.selected=g.settings.mode
	g.prefs.apply(g)

func sign_out():
	token=""
	login_name=""
	ready_for_play=false
	prefs_dirty=false
	refresh_pending=false
	refresh_after=0
	want_reward=false
	g.settings.ip="127.0.0.1"
	g.settings.port="28998"
	if FileAccess.file_exists(SESSION):DirAccess.remove_absolute(ProjectSettings.globalize_path(SESSION))
	g.ui.front.reel.active=false
	g.ui.show_page("account")

func run(op,extra={}):
	if busy:return
	busy=true
	var data=extra.duplicate()
	data.op=op
	if token!="":data.token=token
	var reply=await request(data)
	# A reply can be lost after a purchase or toggle was already committed.
	# Retry reads and idempotent writes only. Reconcile other operations by reading.
	if reply==DOWN and op in ["profile","settings","promo"]:
		await get_tree().create_timer(.6).timeout
		reply=await request(data)
	busy=false
	if reply!=DOWN and g.msg==DOWN.error:g.msg=""
	if op=="logout":
		sign_out()
		return
	if reply.has("error"):
		if reply.get("expired",false):sign_out()
		if op=="promo" and ready_for_play:
			g.ui.promo_result(reply.error,false)
			return
		if op=="settings" and ready_for_play:
			prefs_dirty=true
			sync_after=Time.get_ticks_msec()+15000
		if reply==DOWN and ready_for_play:
			if op!="settings":
				refresh_pending=true
				refresh_after=Time.get_ticks_msec()+5000
			if g.ui.screen in g.ui.front.PAGES:g.ui.front.flash(reply.error)
			else:g.msg=reply.error
		else:g.msg=reply.error
		return
	if op in ["create","connect"]:
		if g.ui.screen!=op or g.phase!="menu":return
		g.connect_server(g.Matchmaking.VPS,int(reply.port))
		g.net.ticket=reply.ticket
		g.net.invite=reply.code
		return
	if op=="ticket":
		if g.ui.screen!="matches":return
		var dest=SessionAddress.parse(g.match_target,str(g.Matchmaking.PORT))
		if dest.is_empty():return
		g.practice=false
		g.net.team=-1
		g.connect_server(dest.ip,dest.port+int(solo),g.ui.play_menu.selected)
		g.net.ticket=reply.ticket
		return
	if !reply.has("profile"):return
	var career=g.net.career
	var pool=career.case_pool()
	var previous=career.fahrenheit
	var p=reply.profile
	for field in ["fahrenheit","ice","cases","day","week","gadget"]:career.set(field,int(p[field]))
	for field in ["weapons","recipes","crafted","guns","kinds","progress"]:
		career.set(field,p[field].map(func(i):return int(i)))
	if !ready_for_play:
		token=reply.get("token",token)
		login_name=reply.name
		var f=FileAccess.open(SESSION,FileAccess.WRITE)
		if f:f.store_string(token)
		ready_for_play=true
		restore_settings(p.settings)
		g.ui.show_page("home")
		g.msg=""
		if launch_pending:
			launch_pending=false
			var args=OS.get_cmdline_user_args()
			var port=int(g.option("--port",str(g.Matchmaking.PORT)))
			if args.has("--join"):g.connect_server(g.option("--join","127.0.0.1"),port)
			elif args.has("--host"):
				g.chosen_mode=clampi(int(g.option("--mode","3")),0,g.Matchmaking.ARENAS.size()-1)
				g.chosen_map=clampi(int(g.option("--map","0")),0,3)
				g.bot_count=clampi(int(g.option("--bots","0")),0,g.seats(g.chosen_mode)-1)
				g.host(port,true)
	if want_reward and op=="profile":
		want_reward=false
		career.record_reward(previous)
	if op=="promo":
		g.ui.promo_result("Вся экипировка открыта" if reply.unlocked else "Вся экипировка уже открыта",true)
	elif op=="case" and reply.has("prize"):
		var prize=reply.prize
		prize[1]=int(prize[1])
		g.ui.front.reel.spin(g.ui.front,pool,prize)
	elif op=="buy":g.ui.front.flash("Оружие «%s» куплено"%g.C.items[extra.value].title)
	elif op=="craft":g.ui.front.flash("Предмет «%s» открыт"%g.C.names[extra.value])

const SessionAddress=preload("res://Networking/address.gd")

func join(with_bots):
	solo=with_bots
	run("ticket")

func equipment(menu,key):
	var p=g.net.career
	var value=menu.kind
	var op=""
	match key:
		"use_gadget":
			op="gadget"
			value=menu.device
		"remove":
			if menu.selected_slot==5:
				op="gadget"
				value=p.gadget
			else:
				op="weapon"
				value=g.C.at_slot(p.guns,menu.selected_slot)
		"use_gun":
			value=menu.gun
			op="weapon" if value in p.weapons else "buy"
			if op=="buy" and p.fahrenheit<p.PRICE[value]:
				menu.flash("Не хватает %d °F"%[p.PRICE[value]-p.fahrenheit])
				return true
		"craft_now":op="craft"
		"use_snow":op="snow"
		"earlier","later":op=key
		_:
			if !key.begins_with("pick/"):return false
			value=int(key.substr(5))
			if value in g.C.GADGETS:
				menu.device=value
				if value==p.gadget:return true
				op="gadget"
			else:
				if value in p.guns:return true
				op="weapon"
	run(op,{"value":value})
	return true
