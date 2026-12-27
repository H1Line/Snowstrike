extends Control
const Lobby=preload("res://Lobby/lobby.gd")
const C=preload("res://Inventory/catalog.gd")
const ink=Color("101b30")
const soft=Color("aec2d4")
const gold=Color("ffd088")
const snow=Color("f4faff")
const blue=Color("85dbff")
const red=Color("ff8563")
const teams=[red,blue]
const shade=Color("101c32ed")
var play_menu=preload("res://UI/play_menu.gd").new()
const BuildHUD=preload("res://UI/build_hud.gd")
var delivery=preload("res://UI/delivery.gd").new()
var build_action=-1
var assault_panel
const AccountMenu=preload("res://UI/account_menu.gd")
var account_menu
var promo=LineEdit.new()
var promo_filter=RegEx.create_from_string("[^A-Za-z0-9]")
var promo_status=""
var promo_ok=false
var promo_pending=false
var admin=preload("res://UI/host_panel.gd").new()
var front=preload("res://UI/career_menu.gd").new()
var font=SystemFont.new()
var heavy=SystemFont.new()
var g
var screen="home"
var rows=[]
var zones=[]
var idx=0
# Minimum, maximum and increment shared by the track, wheel and keyboard.
const SLIDERS={
	"fov":{"min":55.,"max":110.,"step":1.},
	"sensitivity":{"min":.2,"max":9.,"step":.1},
	"volume":{"min":0.,"max":100.,"step":1.}
}
var dragging_slider=false
var editing=""
var has_vpn=false
var vpn_only=false
var address_idx=0
var room_page=0
var direct_entry=false
var confirm_internet=false
var fresh=false
var binding=-1
var feed=preload("res://UI/match_events.gd").new()
var eliminations=[]
var active=false
var suppress_click=false
var fire_pressed=false
var tapped_flags=0
var use_pressed=false
var grabbed_wire=false
var wire_tap_ticks=0
var aiming=false
const Guide=preload("res://UI/throw_guide.gd")
var reload_time=-1.
var radial=false
var cursor=Vector2.ZERO
var choice=-1
const HOLD_R=.24

func setup(game):
	g=game
	assault_panel=preload("res://UI/AssaultHUD.tscn").instantiate()
	assault_panel.game=g
	add_child(assault_panel)
	if OS.has_feature("editor") and (g.has_meta("preview") or OS.get_cmdline_user_args().has("--map-tools")):
		var debug=load("res://Level/debug.gd").new()
		debug.game=g
		add_child(debug)
	font.font_names=["Arial","DejaVu Sans"]
	font.font_weight=650
	heavy.font_names=["Arial Black","DejaVu Sans"]
	heavy.font_weight=900
	set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	front.setup(self)
	play_menu.setup(self)
	promo.position=Vector2(304,465)
	promo.size=Vector2(342,44)
	promo.placeholder_text="Промокод"
	AccountMenu.style_field(promo,self)
	add_child(promo)
	promo.text_changed.connect(edit_promo)
	promo.text_submitted.connect(func(_value):submit_promo())
	if g.accounts:
		account_menu=AccountMenu.new()
		add_child(account_menu)
		account_menu.setup(self)
	g.changed.connect(state_change)
	g.feedback.connect(event)
	state_change()

func edit_promo(value):
	var clean=promo_filter.sub(value,"",true).to_upper().left(16)
	if clean!=value:
		var caret=promo_filter.sub(value.left(promo.caret_column),"",true).length()
		promo.text=clean
		promo.caret_column=mini(caret,clean.length())
	promo_status=""

func submit_promo():
	if promo_pending or screen!="settings":return
	edit_promo(promo.text)
	if promo.text.is_empty():
		promo.grab_focus()
		return
	if !g.accounts:
		promo_result("Требуется вход в аккаунт",false)
		return
	promo.release_focus()
	promo_pending=true
	promo.editable=false
	promo_status=""
	# A slider change may still be syncing when Enter is pressed.
	var code=promo.text
	while g.accounts.busy:
		await get_tree().process_frame
		if screen!="settings" or !g.accounts.ready_for_play:
			promo_result("",false)
			return
	g.accounts.run("promo",{"code":code})

func promo_result(message,ok):
	promo_pending=false
	promo.editable=true
	if screen!="settings":return
	if ok:promo.clear()
	promo_status=message
	promo_ok=ok

func state_change():
	delivery.stage=-1
	delivery.placing=false
	feed.clear()
	eliminations.clear()
	if g.phase=="menu" and screen=="search":
		show_page("matches")
		return
	if g.phase=="menu" and screen=="joining" and g.msg!="":
		show_page("connect")
		return
	if g.phase in ["lobby","play"]:
		g.view.focus=0
		g.view.hurt_time=0.
		g.view.hit_time=0.
		show_page("play")
	else:show_page("home" if g.phase=="menu" else g.phase)
func event(d):
	if d[0]=="text":feed.post(d[1],blue)
	elif d[0]=="out":feed.post(d[2],red,false,1.98,d[4])
	elif d[0]=="horn":feed.post("Сигнал к атаке",gold,true)
	if d[0]=="out" and d.size()>=6 and d[3]==g.net.local and d[5]!=d[3]:
		eliminations.push_front([d[4],0.])
		if eliminations.size()>3:eliminations.pop_back()
		g.audio.fx("eliminate",null,3)

func show_page(page):
	build_action=-1
	if account_menu:
		if !g.accounts.ready_for_play:page="account"
		if page=="account":account_menu.open()
		else:account_menu.hide()
	if screen=="matches":play_menu.status.close()
	finish_slider()
	admin.reset()
	confirm_internet=false
	if page=="pause" and g.phase=="lobby":page="lobby"
	if screen=="connect":g.net.discovery.close()
	if page=="connect":
		room_page=0
		g.net.discovery.browse(Lobby.Address.radmin())
		direct_entry=g.net.discovery.socket==null or (screen=="joining" and direct_entry)
	if page=="create":
		has_vpn=Lobby.Address.radmin()!=""
		vpn_only=false
	if page=="lobby":address_idx=0
	reset_radial()
	aiming=false
	fire_pressed=false
	tapped_flags=0
	use_pressed=false
	grabbed_wire=false
	wire_tap_ticks=0
	if g.view:g.view.wire_outline.hide()
	if page!="play" and g.net.server and g.players.has(g.net.local):g.players[g.net.local].cancel_throw()
	if page=="play":
		suppress_click=true
		g.msg=""
	# Ignore input for the old page until the new hit regions are drawn.
	rows.clear()
	zones.clear()
	screen=page
	promo.visible=page=="settings"
	if !promo.visible:
		promo.clear()
		promo_status=""
	if page=="delivery":delivery.tablet.open(self)
	else:delivery.tablet.hide()
	idx=2+int(g.net.career.cases>0) if page=="home" else 0
	if page=="modes":idx=play_menu.ORDER.find(play_menu.selected)
	if page=="home" and g.accounts:idx+=1
	if page=="matches":idx=1
	if page=="joining" and g.net.match_mode>=0:screen="search"
	if page=="admin":idx=maxi(0,g.players.size()-1)
	binding=-1
	editing=""
	active=page=="play"
	Input.mouse_mode=Input.MOUSE_MODE_CAPTURED if active else Input.MOUSE_MODE_VISIBLE
	queue_redraw()

func _process(dt):
	delivery.process(self)
	if g.phase=="menu" and play_menu.selected==g.rules.MEGA:g.prepare_map()
	front.prepare()
	if screen=="matches":play_menu.status.poll(g.match_target)
	if front.reel.active:front.reel.advance(front,dt)
	if screen=="admin" and !g.can_manage():state_change()
	if screen=="connect":g.net.discovery.poll()
	if !Input.is_mouse_button_pressed(MOUSE_BUTTON_LEFT):suppress_click=false
	if reload_time>=0:
		var local=g.players.get(g.net.local)
		if !active or !local or local.hp<=0:reset_radial()
		else:
			reload_time+=dt
			if reload_time>=HOLD_R:
				radial=true
				aiming=false
	if !g.offline_pause():feed.tick(dt)
	for entry in eliminations:entry[1]+=dt
	if eliminations.size() and eliminations.back()[1]>2.:eliminations.pop_back()
	queue_redraw()

func panel(x,y,w,h,c):
	draw_rect(Rect2(x,y,w,h),c)

func plate(x,y,w,h,c,cut=7):
	draw_colored_polygon(PackedVector2Array([Vector2(x+cut,y),Vector2(x+w,y),Vector2(x+w-cut,y+h),Vector2(x,y+h)]),c)

func card(x,y,w,h,edge=Color("829ebbb0"),fill=shade,cut=8):
	plate(x-1,y+2,w+2,h+1,Color("07122380"),cut)
	plate(x,y,w,h,edge,cut)
	plate(x+1,y+1,w-2,h-2,fill,cut)

func inset(x,y,w,h,top,bottom):
	panel(x,y,w,2,top)
	panel(x,y,2,h,top)
	panel(x+w-2,y+2,2,h-2,bottom)
	panel(x+2,y+h-2,w-2,2,bottom)

func txt(s,x,y,px=18,col=snow,f=null,alignment=HORIZONTAL_ALIGNMENT_LEFT,width=-1):
	var face=font if f==null else f
	draw_string(face,Vector2(x,y),str(s),alignment,width,px,col)
func mid(s,x,y,px=18,col=snow,f=null):
	txt(s,x-280,y,px,col,f,HORIZONTAL_ALIGNMENT_CENTER,560)
func right(s,x,y,px=18,col=snow,f=null):
	txt(s,x-405,y,px,col,f,HORIZONTAL_ALIGNMENT_RIGHT,405)
func line(a,b,c,width=2):draw_line(a,b,c,width)

func badge(value,x,y,w,h,tint=blue,px=14):
	plate(x,y,w,h,tint,4)
	mid(value,x+w*.5,y+h*.5+px*.35,px,ink,heavy)

func rewards(y):
	var career=g.net.career
	if career.last_reward=="":return
	if career.reward_bonus>0:
		right(career.last_reward,560,y,17,gold,heavy)
		txt("+%d °F за задания"%career.reward_bonus,583,y,16,blue)
	else:mid(career.last_reward,576,y,17,gold,heavy)

func slider_track(row):
	return Rect2(row.position.x+218,row.get_center().y-4,row.size.x-304,8)

func draw_slider(key,value,row,chosen):
	var track=slider_track(row)
	var limits=SLIDERS[key]
	var fraction=clampf(inverse_lerp(limits.min,limits.max,g.settings[key]),0.,1.)
	var fill=roundf(track.size.x*fraction)
	var x=track.position.x+fill
	var y=track.get_center().y
	var color=ink if chosen else blue
	panel(track.position.x,y-4,track.size.x,8,Color("101b3040") if chosen else Color("405875"))
	panel(track.position.x,y-4,fill,8,color)
	var half=13 if chosen and dragging_slider else 10
	plate(x-8,y-half,16,2*half,color,4)
	line(Vector2(x+1,y-5),Vector2(x-1,y+5),gold if chosen else ink,2)
	mid(value,row.end.x-42,y+6,18,color)

func set_slider(key,value):
	var limits=SLIDERS[key]
	var v=snappedf(clampf(value,limits.min,limits.max),limits.step)
	g.settings[key]=roundi(v) if key=="volume" else v
	if key=="volume":g.prefs.apply_volume()

func drag_slider(x):
	var track=slider_track(zones[idx])
	var limits=SLIDERS[rows[idx]]
	var fraction=clampf((x-track.position.x)/track.size.x,0.,1.)
	set_slider(rows[idx],lerpf(limits.min,limits.max,fraction))

func finish_slider():
	if dragging_slider:
		dragging_slider=false
		g.prefs.write()

func button(key,label,x,y,w,h=41,value="",accent=false):
	var chosen=idx==rows.size()
	rows.append(key)
	zones.append(Rect2(x,y,w,h))
	var fg=ink if chosen else snow
	var hue=gold if chosen else (blue if accent else Color("597591"))
	card(x,y,w,h,snow if chosen else hue,hue if chosen else (Color("274863") if accent else Color("1d3049")))
	txt(label,x+18,y+h*.5+6,19 if h>=39 else 16,fg,heavy if accent else font)
	if screen=="settings" and key in SLIDERS:
		draw_slider(key,value,zones.back(),chosen)
	elif screen=="settings" and value!="":
		var color=fg if chosen else blue
		mid(value,x+w-84,y+h*.5+6,18,color)
		for dir in [-1,1]:
			var at=Vector2(x+w-84+dir*56,y+h*.5)
			plate(at.x-19,at.y-15,38,30,Color("ffffff26") if !chosen else Color("101b301f"),5)
			draw_polyline(PackedVector2Array([at+Vector2(-dir*3,-6),at+Vector2(dir*3,0),at+Vector2(-dir*3,6)]),color,2.5,true)
	elif value!="":
		right(value,x+w-15,y+h*.5+6,18 if h>=39 else 16,fg if chosen else blue)
	elif accent or chosen:
		right("›",x+w-15,y+h*.5+7,22,fg,heavy)

# Original block letters on a seven-row grid, drawn at integral scale.
const glyphs={
	"S":[30,49,48,30,3,35,30],"N":[51,59,59,63,55,55,51],
	"O":[30,51,51,51,51,51,30],"W":[99,99,107,107,127,119,99],
	"T":[63,63,12,12,12,12,12],"R":[62,51,51,62,54,51,51],
	"I":[30,30,12,12,12,30,30],"K":[51,54,60,56,60,54,51],
	"E":[63,48,48,62,48,48,63],"9":[30,51,51,31,3,6,28],
	"8":[30,51,51,30,51,51,30],"'":[3,3,2,0,0,0,0]
}

func stamp(word,x,y,unit,light,dark):
	var origin=x
	for layer in [2,1,0]:
		x=origin
		for ch in word:
			var width=7 if ch=="W" else (2 if ch=="'" else 6)
			for row in 7:
				var bits=glyphs[ch][row]
				for col in width:
					if bits&(1<<(width-1-col)):
						var c=ink if layer==2 else (dark if layer==1 else light.lerp(dark,row*.055))
						var pad=3 if layer==2 else 0
						panel(x+col*unit-pad,y+row*unit+layer*4-pad,unit+pad*2,unit+pad*2,c)
			x+=(width+1)*unit

func server_browser():
	var search=g.net.discovery
	var keys=search.rooms.keys()
	var pages=maxi(1,ceili(keys.size()/2.0))
	room_page=mini(room_page,pages-1)
	var s=g.settings
	button("nick","Имя",304,101,540,40,s.nick+("▌" if editing=="nick" else ""))
	button("team","Команда",304,147,540,40,Lobby.teams[posmod(s.team,3)])
	txt("КОМНАТЫ RADMIN VPN",307,228,15,blue,heavy)
	if pages>1:
		button("rooms","Ещё",694,205,150,30,"%d из %d"%[room_page+1,pages])
	if keys.is_empty():
		panel(304,244,540,72,Color("1c2a40"))
		mid(search.status,574,285,15,soft)
	for i in mini(2,keys.size()-room_page*2):
		var key=keys[room_page*2+i]
		var room=search.rooms[key]
		var title="Микрорайон" if room.map==4 else g.Arena.titles[room.map]
		var y=244+i*42
		var chosen=idx==rows.size()
		button("room/"+key,title,304,y,540,36,"Войти" if room.people<room.capacity else "Мест нет",true)
		badge(search.code(key),535,y+6,91,24,snow if chosen else blue)
		mid("%d из %d"%[room.people,room.capacity],687,y+24,15,ink if chosen else snow)
	txt("ПРЯМОЕ ПОДКЛЮЧЕНИЕ",307,376,15,blue,heavy)
	button("direct","Скрыть адрес" if direct_entry else "Ввести адрес вручную",304,393,540,38,"−" if direct_entry else "+")
	if direct_entry:
		button("ip","Адрес",304,439,540,40,s.ip.right(26)+("▌" if editing=="ip" else ""))
		button("port","Порт",304,485,210,40,s.port+("▌" if editing=="port" else ""))
		button("begin","Войти по адресу",521,485,323,40)
	button("back","Назад",304,553 if direct_entry else 445,540)
	idx=mini(idx,rows.size()-1)

func options():
	panel(0,0,1152,648,Color("0209198f"))
	card(263,20,626,372 if screen=="pause" else (500 if screen=="connect" and !direct_entry else 608),Color("6b8bae"),Color("0f1b30f7"),19)
	for j in 3:plate(297+j*17,20,19,7,blue if j<2 else red,4)
	var heading={"create":"Создать матч","practice":"Тренировка","connect":"Подключиться","settings":"Настройки","controls":"Управление","pause":"Меню матча","joining":"Подключение…","lobby":"Разминка"}
	txt(heading.get(screen,""),302,79,33,snow,heavy)
	if screen=="connect":
		server_browser()
	elif screen in ["create","practice"]:
		var i=0
		for row in Lobby.rows(g,screen):
			button(row[2],row[0],304,108+i*47,540,40,str(row[1]).right(26)+("▌" if editing==row[2] else ""))
			i+=1
		button("begin","Создать лобби" if screen=="create" else "Начать",304,485,540,43,"",true)
		button("back","Назад",304,538,540)
	elif screen=="settings":
		var k=g.settings
		var i=0
		for row in [["fov","Угол обзора",str(roundi(k.fov))+"°"],["sensitivity","Чувствительность","%.1f"%k.sensitivity],["volume","Громкость",str(k.volume)+"%"],["screen","Во весь экран",yn(k.screen)],["bob","Покачивание",yn(k.bob)],["fx","Эффекты движения и снег",yn(k.fx)]]:
			button(row[0],row[1],304,105+i*51,540,44,row[2])
			i+=1
		button("controls","Назначение клавиш",304,411,540)
		button("promo","Проверяем…" if promo_pending else "Активировать",658,465,186,44)
		if promo_status!="":mid(promo_status,574,537,16,blue if promo_ok else gold)
		button("back","Готово",304,557,540,42,"",true)
	elif screen=="controls":
		for i in g.prefs.keys.size():
			button("key"+str(i),g.prefs.labels[i],304,89+i*31,540,28,"Нажмите…" if binding==i else g.prefs.key(i))
		button("back","Готово",304,562,540)
	elif screen=="pause":
		txt("Матч продолжается" if g.net.online else "Пауза",310,121,18,soft)
		button("resume","Продолжить",304,176,540,44,"",true)
		button("settings","Настройки",304,228,540)
		if g.net.server:button("again","Перезапустить",304,280,540)
		button("leave","В главное меню",304,335,540)
	elif screen=="joining":
		txt(g.net.destination.left(46),306,159,20,blue)
		var seconds=ceili(maxi(0,g.net.deadline-Time.get_ticks_msec())/1000.)
		txt(g.net.stage,306,202,18,soft)
		badge("%d с"%seconds,773,179,68,31)
		button("leave","Отмена",304,555,540)
	elif screen=="lobby":
		if g.can_start():button("start_match","Играть",644,46,200,43,"",true)
		else:right("Ждём ведущего",842,74,17,gold)
		var map_name=g.arena.level.title if g.arena.level and !g.arena.front else g.Arena.titles[g.arena.index]
		txt(map_name,307,118,19,blue,heavy)
		right(g.rules.titles[g.rules.mode],840,118,17,snow)
		badge("%d из %d"%[g.players.size(),g.capacity],306,128,80,25)
		txt("UDP %d"%g.net.port,410,146,15,soft)
		if g.net.discovery.local_ip!="":right(g.net.discovery.code(g.net.discovery.local_ip+":"+str(g.net.port)),840,146,16,blue,heavy)
		var slots=[0,0]
		for p in g.players.values():
			var x=314+p.team*270
			var y=174+slots[p.team]*23
			txt(p.nick,x,y,16,teams[p.team],null,HORIZONTAL_ALIGNMENT_LEFT,224)
			if p.uid==g.leader:right("★",x+248,y,16,gold)
			slots[p.team]+=1
		if g.net.server:host_address()
		button("resume","Вернуться к разминке",304,502,540,43,"",!g.can_start())
		button("settings","Настройки",304,555,265)
		button("leave","Выйти",579,555,265)

func host_address():
	var web=g.net.internet
	var current=g.net.addresses[address_idx]
	var addr=Lobby.Address.format(current[1],g.net.port)
	var label=current[0]+(" ›" if g.net.addresses.size()>1 else "")
	button("address",label,304,406,355,36,addr if addr.length()<23 else addr.left(10)+"…"+addr.right(10))
	button("copy","Копировать",665,406,179,36)
	if g.net.restricted:return
	if web.active:
		button("copy_web","Копировать",304,450,355,36,web.endpoint)
		button("close_web","Закрыть порт",665,450,179,36)
	elif web.worker.is_started():
		txt("Настройка UPnP…",312,474,16,soft)
	elif confirm_internet:
		button("cancel_web","Отмена",304,450,151,36)
		button("allow_web","Открыть UDP в интернет на 1 час",461,450,383,36)
	else:
		button("internet",web.error if web.error!="" else "Игра через интернет",304,450,540,36,"UPnP" if web.error=="" else "")

func yn(b):return "Вкл" if b else "Выкл"

func _draw():
	# Inserting the search action must not move keyboard focus to a different button.
	if screen=="matches" and idx>0 and !rows.is_empty():
		if play_menu.status.available and !rows.has("queue"):idx+=1
		elif !play_menu.status.available and rows.has("queue"):idx=maxi(1,idx-1)
	rows.clear()
	zones.clear()
	if screen=="account":account_menu.draw_form()
	elif screen=="modes":play_menu.modes()
	elif screen in ["matches","search"]:play_menu.matches()
	elif screen in front.PAGES:front.draw()
	elif screen in ["delivery","salvo"]:delivery.draw(self)
	elif screen=="admin":admin.draw(self)
	elif screen=="end":
		if g.view.ceremony.stage and !g.prefs.held(11):g.view.ceremony.results(self)
		else:board(true)
	elif active and g.view.ceremony.flying and !g.prefs.held(11):g.view.ceremony.intro(self)
	elif active:
		var p=g.players.get(g.net.local)
		if p:
			hud(p)
			if radial:draw_radial(p)
			elif g.prefs.held(11):board(false)
			if p.hp>0:incoming(p)
	else:options()
	if g.msg!="":
		var y=141 if screen in front.EQUIPMENT else (84 if screen in front.PAGES else 1)
		var width=clampf(font.get_string_size(g.msg,HORIZONTAL_ALIGNMENT_LEFT,-1,17).x+42,300,1112)
		plate(576-width*.5,y,width,35,ink)
		mid(g.msg,576,y+24,17,gold)

func board(done):
	card(217,54,718,537,Color("6b8bae"),Color("0d192df9"),18)
	var head="ТАБЛИЦА"
	if done:
		head="ПОБЕДА" if g.rules.winner<2 else "НИЧЬЯ"
		if g.rules.winner in [0,1]:mid(Lobby.teams[g.rules.winner].to_upper(),576,124,16,teams[g.rules.winner],heavy)
	mid(head,576,100,29,snow,heavy)
	if !done and g.rules.mode==3 and g.phase=="play":
		mid("Резерв наступающих",548,124,15,red)
		badge(g.rules.assault.lives,644,106,46,23,red)
	for t in 2:
		var x=242+340*t
		txt(Lobby.teams[t],x+9,150,16,teams[t],heavy)
		right("Устр.",x+219,150,14,soft)
		right("Выб.",x+267,150,14,soft)
		right("Пинг",x+319,150,14,soft)
		var y=181
		for p in g.players.values():
			if p.team!=t:continue
			plate(x,y-21,329,28,Color("31445d") if p.uid==g.net.local else Color("1a2c46"))
			plate(x,y-21,10,28,teams[t],4)
			txt(p.nick,x+14,y,15,teams[t],null,HORIZONTAL_ALIGNMENT_LEFT,173)
			right(p.kills,x+219,y,15)
			right(p.deaths,x+267,y,15)
			right("БОТ" if p.uid<0 else str(p.ping),x+319,y,15)
			y+=31
	if done:
		rewards(503)
		var timer="Возврат к разминке через %d с" if g.net.online else "Следующий матч через %d с"
		if g.net.match_mode>=0:timer="Возврат в меню через %d с"
		mid(timer%ceili(g.remaining),576,530,18,soft)
		button("leave","В главное меню",443,541,264,37)

func world_tag(pos,s,col,occupied=null,detail=""):
	var cam=g.view.camera
	if cam.is_position_behind(pos):return
	var pt=cam.unproject_position(pos)
	if pt.x<20 or pt.x>1132 or pt.y<64 or pt.y>550:return
	var w=font.get_string_size(str(s),HORIZONTAL_ALIGNMENT_LEFT,-1,14).x+14
	var detail_width=0.
	if detail!="":
		detail_width=heavy.get_string_size(detail,HORIZONTAL_ALIGNMENT_LEFT,-1,13).x+14
		w+=detail_width
	if occupied!=null:
		pt.x=clampf(pt.x,w*.5+5,1147-w*.5)
		var box=Rect2(pt.x-w*.5-4,pt.y-16,w+8,23)
		for i in 3:
			if !occupied.any(func(previous):return previous.intersects(box)):break
			if i==2 or pt.y<88:return
			pt.y-=24
			box.position.y-=24
		occupied.append(box)
	plate(pt.x-w/2-3,pt.y-15,w+6,21,shade,4)
	mid(s,pt.x-detail_width*.5,pt.y+1,14,col)
	if detail!="":badge(detail,pt.x+w*.5-detail_width,pt.y-14,detail_width,19,col,13)

func player_tags(v,p):
	var ids=v.visible_players.keys()
	ids.sort_custom(func(a,b):return v.visible_players[a]<v.visible_players[b])
	var occupied=[]
	for id in ids:
		var other=g.players.get(id)
		if !other or other==p or other.hp<=0:continue
		var top=v.rendered_position(other)+Vector3.UP*(other.get_node("Hull").shape.height+.27)
		if v.visible_players[id]<=v.NAME_RANGE*v.NAME_RANGE:
			world_tag(top,other.nick,teams[other.team],occupied)
		elif other.team==p.team and !v.camera.is_position_behind(top):
			var xy=v.camera.unproject_position(top)
			if xy.y>62 and xy.y<545:
				draw_colored_polygon(PackedVector2Array([xy+Vector2(-5,-4),xy+Vector2(5,-4),xy+Vector2(0,3)]),teams[p.team])

func scope_overlay(index):
	var center=Vector2(576,324)
	var dark=Color("081120")
	for i in 4:
		var d=Vector2.RIGHT.rotated(i*PI*.5)
		var side=Vector2(-d.y,d.x)
		draw_line(center+d*5,center+d*165,dark,1.3,true)
		draw_line(center+d*165,center+d*239,dark,5,true)
		for k in range(1,8):
			var c=center+d*k*20
			var span=side*(5 if k%2 else 3)
			draw_line(c-span,c+span,dark,1.3,true)
	draw_circle(center,2.1,Color("f23c34"),true,-1,true)
	for j in C.ZOOMS.size():
		var x=512+j*64
		var current=j==index
		plate(x-27,590,54,30,gold if current else ink)
		mid(str(C.ZOOMS[j])+"×",x,611,16,ink if current else soft,heavy)

func quick_slots(p):
	# A shared base keeps the keys aligned, including empty slots.
	var team=teams[p.team]
	draw_colored_polygon(PackedVector2Array([Vector2(385,590),Vector2(767,590),Vector2(824,648),Vector2(328,648)]),Color(ink.lerp(team,.24),.94))
	line(Vector2(329,648),Vector2(386,590),team,2)
	line(Vector2(823,648),Vector2(766,590),team,2)
	for number in range(1,6):
		var id=C.at_slot(p.owned,number)
		var x=[391,479,575,671,781][number-1]
		var selected=id==p.slot
		var accent=gold if selected else (blue if id!=-1 else Color("829ab4"))
		if number!=5 and id!=-1:accent=team.lightened(.18) if selected else team
		front.slot_icon(number,id,p.hand_kind,x,583,selected,false,false,team)
		if number==5 and id!=-1:
			plate(x+32,599,24,20,accent,4)
			mid(p.charges,x+44,614,14,ink,heavy)
		if selected:plate(x-17,624,34,22,accent,5)
		mid(number,x,641,16,ink if selected else accent,heavy)
	var left=p.motion.dash_cooldown
	var ready=left==0 and (p.motion.air_dash or p.motion.grounded)
	plate(258,584,94,34,shade)
	if left:
		txt("Рывок",265,606,13,soft)
		right("%.1f"%(ceilf(left/6.)*.1),346,606,14,blue,heavy)
	else:mid("Рывок",305,606,14,blue if ready else soft)
	panel(263,612,84*(1.-float(left)/p.motion.DASH_COOLDOWN_TICKS),3,blue if ready else soft)

func free_key(challenge):
	# A custom binding must not fire an action when clearing a lock.
	var keys=g.snow.RESPONSE_KEYS
	var start=keys.find(challenge)
	for i in keys.size():
		var code=keys[(start+i)%keys.size()]
		if g.rules.mode==g.rules.MEGA and code in BuildHUD.KEYS:continue
		if code not in g.prefs.keys:return code
	return challenge

func incoming(p):
	var alert=g.snow.warning(p)
	if !alert:return
	var key=free_key(alert.key)
	card(408,418,336,52,red,shade)
	front.art("orb"+str(alert.kind),441,444,40,40)
	txt("СНЕЖОК ЛЕТИТ В ВАС",469,440,15,red,heavy)
	txt("Сбросить наведение",469,459,15,snow)
	plate(682,425,48,38,gold,5)
	mid(OS.get_keycode_string(key),706,452,23,ink,heavy)

func combat_feedback(p,v):
	var center=Vector2(576,324)
	if g.settings.fx and p.hp<=30:
		var alpha=(.13+.045*sin(v.timer*4.5))*(1.-p.hp/45.)
		for i in 4:
			var a=[Vector2.ZERO,Vector2(1152,0),Vector2(1152,648),Vector2(0,648)]
			var b=a[(i+1)%4]
			var edge=Color(1.,.12,.16,alpha*2.)
			var clear=Color(edge,0.)
			draw_polygon([a[i],b,b.lerp(center,.32),a[i].lerp(center,.32)],[edge,edge,clear,clear])
	if v.hurt_time>0:
		var angle=v.dmg_dir+v.camera.rotation.y-PI*.5
		var forward=Vector2.from_angle(angle)
		var a=minf(1.,v.hurt_time*3.)
		var col=Color("ff684d",a)
		draw_arc(center,62,angle-.44,angle+.44,22,Color(ink,a),7,true)
		draw_arc(center,62,angle-.44,angle+.44,22,col,4,true)
		var base=center+forward*67
		var side=forward.orthogonal()*8
		draw_colored_polygon([base+side,base+forward*11,base-side],col)
	for i in eliminations.size():
		var row=eliminations[i]
		var t=smoothstep(0.,.16,row[1])*(1.-smoothstep(1.7,2.,row[1]))
		var y=526-i*38+24*(1.-t)
		var w=heavy.get_string_size(row[0],HORIZONTAL_ALIGNMENT_LEFT,-1,16).x+64
		var x=576-w*.5
		plate(x,y-20,w,33,Color(ink,t*.96),6)
		var skull=Vector2(x+21,y-6)
		draw_circle(skull,9,Color(gold,t),true,-1,true)
		panel(x+16,y-1,10,7,Color(gold,t))
		for side in [-1,1]:
			draw_circle(skull+Vector2(3.5*side,1),2.3,Color(ink,t))
			panel(x+20+side*2,y+3,1,3,Color(ink,t))
		txt(row[0],x+41,y+2,16,Color(snow,t),heavy)

func hud(local):
	var r=g.rules
	var v=g.view
	var p=g.players.get(v.watching,local)
	var k=g.prefs
	var speed=Vector2(p.velocity.x,p.velocity.z).length()
	if g.settings.fx and speed>11:
		for j in 28:
			var vec=Vector2(629,0).rotated(j*TAU/28)*Vector2(1,.55)
			line(Vector2(576,324)+vec,Vector2(576,324)+vec*.79,Color(1,1,1,.27),2)
	if p.hp>0:player_tags(v,p)
	if r.mode==2 and g.phase=="play":
		for other in g.players.values():
			if other!=p and other.hp<=0 and other.team==p.team:
				world_tag(v.rendered_position(other)+Vector3.UP*2.26,str(int(other.rescue*66))+"%",teams[p.team],null,k.key(9))
	if r.mode==1 and g.phase=="play":
		if p.uid in r.flags:
			plate(34,481,147,24,shade)
			txt("СНЕГОВИК",46,499,15,gold,heavy)
		for t in 2:
			var at=r.bases[t]+Vector3.UP*2.3
			if g.players.has(r.flags[t]):at=g.players[r.flags[t]].eye()+Vector3.UP*1.16
			world_tag(at,"СНЕГОВИК",teams[t])
	var scoped=p.slot==C.SNIPER and v.aim>.96 and local.hp>0
	if scoped:scope_overlay(v.scope_index)
	if local.hp>0:combat_feedback(local,v)
	if g.phase=="lobby":
		card(389,15,374,34,gold)
		txt("Разминка",404,38,16,gold,heavy)
		badge("%d из %d"%[g.players.size(),g.capacity],501,20,78,24,gold)
		if g.can_start():
			badge("Esc",628,20,44,24,snow)
			right("Играть",748,38,16,snow)
		else:right("Ждём ведущего",748,38,16,snow)
	elif r.mode!=3:
		if r.mode==4 and r.prep<=0:
			world_tag(r.point()+Vector3.UP*2,"ЦЕНТР",gold)
			panel(479,68,192,9,ink)
			panel(479,68,192*absf(r.zone),9,red if r.zone>0 else blue)
		plate(477,15,198,36,shade)
		plate(477,15,47,36,red)
		plate(628,15,47,36,blue)
		mid(r.scores[0],500,41,21,ink,heavy)
		mid(r.scores[1],652,41,21,ink,heavy)
		var seconds=ceili(maxf(0,r.time))
		mid("%02d:%02d"%[floori(seconds/60.),seconds%60],576,40,19,snow,heavy)
	if r.mode==r.MEGA and g.phase=="play":feed.mega(self,g.arena.level,local,p)
	if r.mode==3 and g.phase=="play" and !radial:assault_panel.notices(r.assault,local)
	feed.draw(self)
	var team_color=teams[p.team]
	card(19,565,166,60,snow if p.hp>25 else red)
	plate(26,569,43,38,team_color)
	panel(36,585,22,6,ink)
	panel(44,577,6,22,ink)
	txt(p.hp,76,601,32,snow,heavy)
	if p.recovery_left>0 and p.hp>0:
		var recovery=1.-float(p.recovery_left)/p.RECOVERY_TICKS
		draw_arc(Vector2(155,587),12,-PI*.5,TAU*recovery-PI*.5,32,C.color(2),3,true)
		mid("+",155,592,15,C.color(2),heavy)
	for j in 10:
		var x=26+14*j
		panel(x,611,13,8,Color("42536b"))
		var amount=clampf((p.hp-j*10)/10.,0.,1.)
		if amount>0:panel(x,611,13*amount,8,team_color)
	if p.hp>0 and p==local:
		quick_slots(p)
		var tint=C.color(2) if p.heals>0 else soft
		card(191,567,58,58,tint,shade,0)
		front.art("orb2",222,592,56,56)
		if p.heal_ticks>0 or p.heals==0:
			var remaining=float(p.heal_ticks)/p.HEAL_TICKS if p.heals>0 else 1.
			panel(192,624-56*remaining,56,56*remaining,Color("0913269a"))
		draw_string_outline(heavy,Vector2(195,621),str(p.heals),HORIZONTAL_ALIGNMENT_LEFT,-1,16,4,ink)
		txt(p.heals,195,621,16,snow,heavy)
		var heal_key=k.key(13)
		var width=heavy.get_string_size(heal_key,HORIZONTAL_ALIGNMENT_LEFT,-1,13).x+10
		plate(248-width,568,width,19,snow,4)
		mid(heal_key,248-width*.5,582,13,ink,heavy)
		if r.mode==r.MEGA and g.phase=="play" and !radial:
			BuildHUD.draw(self,p)
			delivery.hud(self,p)

	var col=C.color(p.kind)
	card(854,565,279,60,col)
	plate(858,569,51,52,Color("2a405c"))
	var special=p.slot in C.SPECIAL_AMMO or p.slot==C.ICICLE
	front.art(front.icon_model(p.slot) if special else "orb"+str(p.kind),884,594,52,52,true)
	var desc="Реактивный" if p.slot==C.ROCKET else "Капсула"
	if p.slot==C.ICICLE:desc="Ближний бой"
	txt(desc if special else (C.names[p.kind] if p.slot==7 else C.short_names[p.kind]),914,587,13,col)
	if p.slot!=7:right(C.SLOT_LABEL[C.slot_for(p.slot)],1117,587,14,soft)
	txt(C.items[p.slot].title,912,614,14 if p.slot in C.GADGETS else 17,snow,heavy)
	var reserve="∞" if p.kind==0 else str(p.bag[p.kind])
	if p.slot==7:right(reserve,1116,612,17,snow,heavy)
	elif p.slot in C.GADGETS:right("%d из %d"%[p.charges,C.LIMIT[p.slot]],1116,612,17,snow,heavy)
	elif p.slot!=C.ICICLE:
		right(p.available(),1070,613,18,snow,heavy)
		badge(reserve,1077,594,42,23,col)
	if g.net.online or g.arena.index==3:
		var top=57 if r.mode==r.MEGA else 18
		plate(20,top,142,24,shade)
		mid("%.1f м в секунду"%speed,91,top+17,14,soft)
		if g.net.online:
			plate(166,top,78,24,shade)
			mid("%d мс"%p.ping,205,top+17,14,blue)
	var statuses={"cold":"МОРОЗ","lemon":"ЖЁЛТЫЙ","shield":"ЗАЩИТА"}
	var i=0
	for st in p.effects.times:
		plate(36,522-30*i,168,26,shade)
		var hue={"cold":C.color(4),"lemon":C.color(3),"shield":blue}[st]
		txt(statuses[st],47,541-i*30,15,hue)
		right("%.1f с"%p.effects.times[st],191,541-i*30,14,snow)
		i+=1
	if local.hp<=0:
		var waiting="Возврат через %d с"%ceili(local.wait) if local.wait>0 else ("Заморозка" if r.mode==2 else "До нового раунда")
		if r.mode==r.MEGA and local.wait<=0:waiting="Вы выбыли"
		if r.mode==3 and local.team==r.assault.attack and r.assault.lives==0:waiting="Резерв исчерпан"
		if p!=local:
			plate(366,557,420,58,shade)
			txt("Наблюдение",382,579,15,soft)
			right(p.nick,768,579,17,gold,heavy)
			mid(waiting,576,602,15,snow)
		else:
			plate(457,499,238,32,shade)
			mid(waiting,576,521,16,snow)
	else:
		var center=Vector2(576,324)
		var mark=Vector2.ZERO
		if active and C.throwable(p.slot) and p.wind_ticks>=p.WIND_MIN and !v.guide.is_empty():
			mark=Guide.paint(self,v.camera,v.guide,p.wind_ticks)
		var offset=5.+v.aim*2.
		if v.aim>.5 and p.slot!=C.SNIPER:
			draw_circle(center,6.,Color("ff41232a"),true,-1,true)
			draw_circle(center,3.,Color("590d13cf"),true,-1,true)
			draw_circle(center,2.1,Color("ff3020"),true,-1,true)
			draw_circle(center,.85,Color("ffeaaa"),true,-1,true)
		for j in 4:
			var dir=Vector2.UP.rotated(j*PI/2)
			if mark==Vector2.ZERO and v.aim<=.5:
				line(center+dir*offset,center+dir*(12.-v.aim*1.5),ink,4.-v.aim)
				line(center+dir*offset,center+dir*(11.-v.aim),snow,2.-v.aim)
			if v.hit_time>0:
				dir=dir.rotated(PI/4)
				var d=7+v.hit_time*24
				line(center+dir*d,center+dir*(d+8),ink,5)
				line(center+dir*d,center+dir*(d+8),gold,3)
		if C.throwable(p.slot) and p.wind_ticks>=p.WIND_MIN:
			var power=p.strength()
			if mark!=Vector2.ZERO:center=mark+Vector2.DOWN*13.
			draw_arc(center,20,.62,PI-.62,20,ink,5)
			draw_arc(center,20,.62,.62+(PI-1.24)*maxf(.015,power),20,gold if power>=1 else snow,3)
		if p.refill>0:
			var duration=.72+C.items[p.slot].capacity*.019
			plate(859,554,269,7,ink,2)
			panel(861,555,maxf(.01,265*(1-clampf(p.refill/duration,0,1))),5,blue)
		if v.wire_outline.visible:
			var key=k.key(10)
			var width=maxf(28.,font.get_string_size(key,HORIZONTAL_ALIGNMENT_LEFT,-1,16).x+14.)
			panel(576-width*.5,350,width,26,Color.WHITE)
			panel(578-width*.5,352,width-4.,22,ink)
			mid(key,576,369,16,Color.WHITE,heavy)
		elif g.arena.level and p.motion.transit.active<0 and p.motion.transit.near_line(p.position,p.motion.grounded)>=0:
			var key=k.key(9)
			var key_width=heavy.get_string_size(key,HORIZONTAL_ALIGNMENT_LEFT,-1,14).x+16
			badge(key,1025-key_width,489,key_width,25,snow)
			right("Зиплайн",1112,508,16,snow)
	if r.prep>0 and r.mode!=3:
		feed.banner(self,"Подготовка",gold,ceili(r.prep))

func reset_radial():
	reload_time=-1.
	radial=false
	choice=-1
	cursor=Vector2.ZERO

func draw_radial(p):
	var origin=Vector2(576,324)
	front.wheel(origin,173.,p.choices(),choice,p)
	if choice>=0:
		plate(504,310,144,28,ink)
		mid(C.short_names[choice],576,330,14,C.color(choice))
	var pointer=origin+cursor.limit_length(72.)
	draw_circle(pointer,5.,ink)
	draw_circle(pointer,3.5,snow)

func back():
	if screen=="account":return
	if front.reel.active:
		front.reel.handle(front,"close")
		return
	g.msg=""
	if editing!="":
		editing=""
		g.prefs.write()
	elif binding>=0:binding=-1
	elif screen=="admin":admin.back(self)
	elif screen=="home":return
	elif screen=="modes":show_page(play_menu.modes_from)
	elif screen in ["create","connect","practice"]:show_page("matches")
	elif screen=="search":g.leave()
	elif screen=="controls":show_page("settings")
	elif screen in ["pause","lobby"]:show_page("play")
	elif screen=="play":show_page("pause")
	elif screen in ["end","joining"]:g.leave()
	elif g.phase in ["play","lobby"]:show_page("pause")
	else:show_page("home")

func choose(action,dir=1):
	if action=="promo":
		submit_promo()
		return
	if g.accounts and g.accounts.busy:
		var navigation=action in front.PAGES or action in ["quit","cancel_search","leave","resume","back","equipment","matches","modes","settings","controls"]
		var browsing=action.get_slice("/",0) in ["gun","device","snow","slot"]
		if !navigation and !browsing:return
	g.msg=""
	g.audio.fx("click")
	if action=="submit":
		account_menu.submit()
		return
	if action=="switch_account":
		account_menu.create=!account_menu.create
		account_menu.open()
		return
	if action=="logout":
		g.accounts.run("logout")
		return
	if screen=="admin":
		admin.choose(self,action)
		return
	if front.handle(action):return
	if play_menu.handle(action):return
	if action in ["settings","controls","practice","create","connect"]:
		if action=="practice":
			g.chosen_map=3
			g.chosen_mode=0
			g.bot_count=3
		if action=="create":
			g.bot_count=0
			g.chosen_mode=play_menu.selected
			g.chosen_map=play_menu.ARENAS[g.chosen_mode]
		show_page(action)
		return
	if action.begins_with("key"):
		binding=int(action.substr(3))
		return
	var s=g.settings
	if action.begins_with("room/"):
		var room=g.net.discovery.rooms.get(action.substr(5))
		if !room or room.people>=room.capacity:
			g.msg="Сервер уже недоступен" if !room else "На сервере нет свободных мест"
			return
		Lobby.begin(g,"connect",room)
		return
	match action:
		"direct":direct_entry=!direct_entry
		"rooms":room_page=posmod(room_page+dir,maxi(1,ceili(g.net.discovery.rooms.size()/2.0)))
		"network":vpn_only=!vpn_only
		"address":address_idx=posmod(address_idx+dir,g.net.addresses.size())
		"copy","copy_web":
			var addr=g.net.addresses[address_idx][1]
			var endpoint=g.net.internet.endpoint if action=="copy_web" else Lobby.Address.format(addr,g.net.port)
			if endpoint!="":
				DisplayServer.clipboard_set(endpoint)
				g.msg="Адрес и порт скопированы"
		"internet":
			confirm_internet=true
			idx=rows.find("internet")
		"cancel_web":confirm_internet=false
		"allow_web":
			confirm_internet=false
			if g.net.server and g.net.online and !g.net.restricted:g.net.internet.start(g.net.port)
		"close_web":g.net.internet.stop()
		"quick":
			if g.accounts:
				g.accounts.join(true)
				return
			g.chosen_mode=play_menu.selected
			g.chosen_map=play_menu.ARENAS[g.chosen_mode]
			g.bot_count=g.seats(g.chosen_mode)-1
			Lobby.begin(g,"quick")
		"quit":g.shutdown()
		"begin":Lobby.begin(g,screen)
		"back":back()
		"resume":show_page("play")
		"start_match":g.request_start()
		"again":
			if g.phase=="play":g.start()
		"leave":g.leave()
		"map":
			g.chosen_map=posmod(g.chosen_map+dir,g.Arena.titles.size())
			if g.chosen_map==4:g.chosen_mode=3
			elif g.chosen_map==5:g.chosen_mode=5
			elif g.chosen_mode in [3,5]:g.chosen_mode=0
		"mode":
			g.chosen_mode=posmod(g.chosen_mode+dir,g.rules.titles.size())
			if g.chosen_mode in [3,5]:g.chosen_map=play_menu.ARENAS[g.chosen_mode]
			elif g.chosen_map>=4:g.chosen_map=0
		"level":g.difficulty=posmod(g.difficulty+dir,3)
		"bots":g.bot_count=posmod(g.bot_count+dir,g.seats(g.chosen_mode))
		"team":s.team=posmod(s.team+1+dir,3)-1
		"nick","port","ip":
			editing=action
			fresh=true
		"fx","screen","bob":s[action]=!s[action]
	if action in ["map","mode"]:g.bot_count=mini(g.bot_count,g.seats(g.chosen_mode)-1)
	if action in SLIDERS:
		set_slider(action,s[action]+dir*SLIDERS[action].step)
		g.prefs.write()
	elif action in ["fx","screen","bob","team"]:
		g.prefs.apply(g)
		g.prefs.write()

func _exit_tree():
	play_menu.status.close()

func _notification(what):
	if what==NOTIFICATION_APPLICATION_FOCUS_OUT:finish_slider()
	if what==NOTIFICATION_APPLICATION_FOCUS_OUT and active and g and !g.probe:
		show_page("pause")

func _input(e):
	if screen in front.SHOPS and !front.reel.active and front.showroom.input(e):return
	if delivery.input(self,e):return
	if screen=="account" and e is InputEventKey:return
	if screen=="settings" and promo.has_focus():
		if e is InputEventKey:
			if e.pressed and e.keycode==KEY_ESCAPE:promo.release_focus()
			return
		if e is InputEventMouseButton and e.pressed and !promo.get_rect().has_point(e.position):promo.release_focus()
	if e is InputEventKey and !e.echo and e.physical_keycode==KEY_ALT and e.location==KEY_LOCATION_RIGHT:
		g.prefs.altgr_ctrl=e.pressed and e.ctrl_pressed and g.prefs.keys[7]==KEY_ALT and g.prefs.keys[6]==KEY_CTRL
	if dragging_slider:
		if e is InputEventMouseMotion:
			drag_slider(e.position.x)
		elif e is InputEventMouseButton and e.button_index==MOUSE_BUTTON_LEFT and !e.pressed:
			drag_slider(e.position.x)
			finish_slider()
		elif e is InputEventKey and e.pressed and e.keycode==KEY_ESCAPE:
			finish_slider()
		return
	if e is InputEventKey and e.pressed and !e.echo and admin.hotkey(self,e):return
	if active:
		var current=g.players.get(g.net.local)
		if current and current.hp<=0 and e is InputEventMouseButton:
			if e.pressed and e.button_index in [MOUSE_BUTTON_LEFT,MOUSE_BUTTON_RIGHT,MOUSE_BUTTON_WHEEL_UP,MOUSE_BUTTON_WHEEL_DOWN]:
				g.view.select_ally(1 if e.button_index in [MOUSE_BUTTON_LEFT,MOUSE_BUTTON_WHEEL_DOWN] else -1)
				if e.button_index==MOUSE_BUTTON_LEFT:suppress_click=true
			return
		if current and current.hp>0 and g.rules.mode==g.rules.MEGA and g.phase=="play" and !radial:
			if e is InputEventKey and e.pressed and !e.echo:
				var action=BuildHUD.KEYS.find(e.physical_keycode)
				if action>=0:
					if action<4:build_action=action
					return
			if e is InputEventMouseButton and e.pressed and e.button_index==MOUSE_BUTTON_LEFT and Input.is_physical_key_pressed(KEY_G):
				build_action=4
				suppress_click=true
				return
		if current and current.hp>0 and e is InputEventKey and e.pressed and !e.echo:
			var alert=g.snow.warning(current)
			if alert and (e.physical_keycode if e.physical_keycode else e.keycode)==free_key(alert.key):
				if g.net.server:g.deflect_requested(current.uid,alert.id,alert.key)
				else:g.net.deflect.rpc_id(1,alert.id,alert.key)
				return
		var is_key=e is InputEventKey and !e.echo and e.physical_keycode==g.prefs.keys[8]
		var is_mouse=e is InputEventMouseButton and e.button_index==1 and g.prefs.keys[8]==0
		if (is_key or is_mouse) and current and current.hp>0:
			if current.slot in C.SPECIAL_AMMO or current.slot==C.ICICLE:
				reset_radial()
				return
			if e.pressed:
				if reload_time<0:reload_time=0.
			elif reload_time>=0:
				if !radial:
					if current.slot!=7:g.local_cmd[6]=C.RELOAD
				elif choice>=0 and current.has_snow(choice) and C.accepts(current.slot,choice):g.local_cmd[6]=C.select_kind(choice)
				reset_radial()
			return
		if radial and e is InputEventMouseMotion:
			cursor=(cursor+e.relative).limit_length(127.)
			choice=front.wheel_pick(current.choices(),cursor)
			if choice>=0 and !current.has_snow(choice):choice=-1
			return
		if radial and e is InputEventMouseButton:return
	if active and e is InputEventMouseButton and e.button_index==MOUSE_BUTTON_MIDDLE:
		if e.pressed:g.view.cycle_scope()
		return
	if active and e is InputEventMouseButton and e.button_index==MOUSE_BUTTON_RIGHT:
		var local=g.players.get(g.net.local)
		aiming=e.pressed and local!=null and local.hp>0 and local.slot!=C.ICICLE and !C.throwable(local.slot)
		return
	var kb=e is InputEventKey and e.pressed
	var mouse=e is InputEventMouseButton and e.pressed
	var motion=e is InputEventMouseMotion
	if kb and e.keycode==KEY_F11 and !e.echo:
		g.settings.screen=!g.settings.screen
		g.prefs.apply(g)
		g.prefs.write()
		return
	if kb and e.keycode==KEY_ESCAPE and !e.echo:
		back()
		return
	if active:
		var p=g.players.get(g.net.local)
		if !p or p.hp<=0:return
		var pressed=-1
		if kb and !e.echo:pressed=g.prefs.keys.find(e.physical_keycode)
		if mouse and e.button_index==1 and active:pressed=g.prefs.keys.find(0)
		if pressed==12 and active and !suppress_click:fire_pressed=true
		if pressed==4 and !radial:tapped_flags|=1|p.motion.ledge.PRESS
		if pressed==9 and !radial:tapped_flags|=64
		if pressed==10 and !radial:use_pressed=true
		if pressed==7 and !radial:tapped_flags|=p.motion.DASH
		if pressed==13 and !radial:tapped_flags|=p.HEAL
		if kb and !e.echo and e.keycode>=KEY_1 and e.keycode<=KEY_5:
			reset_radial()
			var id=C.at_slot(p.owned,e.keycode-KEY_1+1)
			if id!=-1:g.local_cmd[5]=id
			return
		if mouse and e.button_index in [4,5]:
			reset_radial()
			var n=p.owned.find(g.local_cmd[5])
			g.local_cmd[5]=p.owned[posmod(n+(1 if e.button_index==5 else -1),p.owned.size())]
			return
	if active:
		if motion:
			var amount=g.settings.sensitivity*.00085/g.view.zoom
			g.local_cmd[2]=wrapf(g.local_cmd[2]-e.relative.x*amount,-PI,PI)
			g.local_cmd[3]=clampf(g.local_cmd[3]-e.relative.y*amount,-1.52,1.52)
		return
	if binding>=0:
		if kb and (e.keycode in [KEY_ENTER,KEY_F11] or (e.keycode>=KEY_1 and e.keycode<=KEY_8)):
			g.msg="Эта клавиша занята"
			return
		if kb or (mouse and e.button_index==1):
			g.msg=""
			g.prefs.rebind(binding,e.physical_keycode if kb else 0)
			binding=-1
		return
	if editing!="" and kb:
		var s=g.settings
		if e.keycode==KEY_ENTER:
			editing=""
			g.prefs.write()
		elif e.keycode==KEY_BACKSPACE:
			s[editing]=s[editing].left(-1)
			fresh=false
		elif e.ctrl_pressed and e.keycode==KEY_V:
			s[editing]=DisplayServer.clipboard_get().strip_edges().left(16 if editing=="nick" else (5 if editing=="port" else 260))
			fresh=false
		elif e.unicode>=32:
			if fresh:s[editing]=""
			fresh=false
			s[editing]=(s[editing]+char(e.unicode)).left(16 if editing=="nick" else (5 if editing=="port" else 260))
		return
	if rows.is_empty():return
	idx=clampi(idx,0,rows.size()-1)
	if motion or mouse:
		if mouse:editing=""
		for i in zones.size():
			if zones[i].has_point(e.position):
				idx=i
				if !mouse:break
				var primary=e.button_index==MOUSE_BUTTON_LEFT
				if screen=="settings":
					if rows[i] in ["back","controls","promo"]:
						if primary:choose(rows[i])
					elif primary and rows[i] in SLIDERS:
						var track=slider_track(zones[i])
						if track.grow(14).has_point(e.position):
							dragging_slider=true
							drag_slider(e.position.x)
					elif primary:choose(rows[i])
					elif e.button_index in [MOUSE_BUTTON_RIGHT,MOUSE_BUTTON_WHEEL_UP,MOUSE_BUTTON_WHEEL_DOWN]:
						choose(rows[i],1 if e.button_index==MOUSE_BUTTON_WHEEL_UP else -1)
				elif primary or (screen!="admin" and screen not in front.PAGES and screen not in play_menu.SCREENS and rows[i]!="start_match"):
					choose(rows[i],-1 if e.button_index in [2,5] else 1)
				break
	if kb:
		if play_menu.navigation(e.keycode):return
		if e.keycode in [KEY_UP,KEY_DOWN]:
			idx=posmod(idx+(1 if e.keycode==KEY_DOWN else -1),rows.size())
		elif e.keycode in [KEY_ENTER,KEY_LEFT,KEY_RIGHT] and !e.echo:
			if (screen=="admin" or screen in front.PAGES or screen in play_menu.SCREENS or rows[idx] in ["start_match","promo"]) and e.keycode!=KEY_ENTER:return
			choose(rows[idx],-1 if e.keycode==KEY_LEFT else 1)
