extends Control
const Lobby=preload("res://Lobby/lobby.gd")
const C=preload("res://Inventory/catalog.gd")
const ink=Color("162032")
const soft=Color("aec2d4")
const gold=Color("ffd088")
const snow=Color("fff6e3")
const blue=Color("8cbfeb")
const red=Color("ea8060")
const teams=[red,blue]
const shade=Color("141d30ed")
const menu=["Играть","Создать матч","Подключиться","Тренировка","Настройки","Выход"]
const actions=["quick","create","connect","practice","settings","quit"]
var font=SystemFont.new()
var heavy=SystemFont.new()
var g
var screen="home"
var rows=[]
var zones=[]
var idx=0
var editing=""
var has_vpn=false
var vpn_only=false
var address_idx=0
var confirm_internet=false
var fresh=false
var binding=-1
var feed=[]
var active=false
var suppress_click=false
var fire_pressed=false
var aiming=false
const Guide=preload("res://UI/throw_guide.gd")
var reload_time=-1.
var radial=false
var cursor=Vector2.ZERO
var choice=-1
const HOLD_R=.24

func setup(game):
	g=game
	var assault_panel=preload("res://UI/AssaultHUD.tscn").instantiate()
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
	g.changed.connect(state_change)
	g.feedback.connect(event)
	state_change()

func state_change():
	feed.clear()
	if g.phase=="menu" and screen=="joining" and g.msg!="":
		show_page("connect")
		return
	show_page("home" if g.phase=="menu" else g.phase)
func event(d):
	if d[0] in ["text","out"]:
		feed.push_front([d[1] if d[0]=="text" else d[2],2.65])
		if feed.size()>3:feed.pop_back()

func show_page(page):
	confirm_internet=false
	if page=="create":
		has_vpn=Lobby.Address.radmin()!=""
		vpn_only=false
	if page=="lobby":address_idx=0
	reset_radial()
	aiming=false
	fire_pressed=false
	if page!="play" and g.net.server and g.players.has(g.net.local):g.players[g.net.local].cancel_throw()
	if page=="play":suppress_click=true
	screen=page
	idx=0
	binding=-1
	editing=""
	active=page=="play"
	Input.mouse_mode=Input.MOUSE_MODE_CAPTURED if active else Input.MOUSE_MODE_VISIBLE
	queue_redraw()

func _process(dt):
	if !Input.is_mouse_button_pressed(MOUSE_BUTTON_LEFT):suppress_click=false
	if reload_time>=0:
		var local=g.players.get(g.net.local)
		if !active or !local or local.hp<=0:reset_radial()
		else:
			reload_time+=dt
			if reload_time>=HOLD_R:
				radial=true
				aiming=false
	for entry in feed:entry[1]-=dt
	if feed.size() and feed.back()[1]<=0:feed.pop_back()
	queue_redraw()

func panel(x,y,w,h,c):
	draw_rect(Rect2(x,y,w,h),c)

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

func button(key,label,x,y,w,h=41,value="",accent=false):
	var chosen=idx==rows.size()
	rows.append(key)
	zones.append(Rect2(x,y,w,h))
	var fg=ink if chosen else snow
	panel(x,y,w,h,Color("f2bb76") if chosen else (Color("345171") if accent else Color("27364e")))
	inset(x,y,w,h,Color("ffe2aa") if chosen else Color("465c73"),Color("aa6941") if chosen else Color("10192b"))
	txt(label,x+18,y+h*.5+6,19 if h>=39 else 16,fg,heavy if accent else font)
	if value!="":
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

func home():
	# Dark screen-printed menu over the actual yard.
	panel(44,40,486,563,Color("0c1226ad"))
	panel(38,34,486,563,Color("172439f7"))
	inset(38,34,486,563,Color("8095a5"),Color("0d1424"))
	stamp("SNOW",74,68,10,snow,blue)
	stamp("'98",375,68,7,gold,red)
	stamp("STRIKE",74,157,10,snow,blue)
	panel(74,255,411,2,Color("657e93"))
	for i in menu.size():
		var y=277+i*48
		rows.append(actions[i])
		zones.append(Rect2(73,y,414,43))
		var chosen=i==idx
		if chosen:
			panel(73,y,414,43,gold)
			inset(73,y,414,43,snow,Color("a36044"))
			for j in 5:panel(94+j*3,y+12+j*2,3,19-4*j,ink)
		else:
			panel(93,y+18,7,7,Color("7492ac"))
		txt(menu[i],124,y+29,21,ink if chosen else snow,heavy if chosen else font)
		if i<menu.size()-1:panel(74,y+45,411,1,Color("314157"))

func options():
	panel(0,0,1152,648,Color("0209198f"))
	panel(263,20,626,372 if screen=="pause" else (447 if screen=="connect" else 608),shade)
	panel(263,20,626,5,blue)
	var heading={"create":"Создать матч","practice":"Тренировка","connect":"Подключиться","settings":"Настройки","controls":"Управление","pause":"Меню матча","joining":"Подключение…","lobby":"Лобби"}
	txt(heading.get(screen,""),302,79,33,snow,heavy)
	if screen in ["create","practice","connect"]:
		var i=0
		for row in Lobby.rows(g,screen):
			button(row[2],row[0],304,108+i*47,540,40,str(row[1]).right(26)+("▌" if editing==row[2] else ""))
			i+=1
		if screen=="connect":txt("Можно вставить адрес с портом через Ctrl+V",309,293,16,soft)
		button("begin","Войти" if screen=="connect" else ("Создать лобби" if screen=="create" else "Начать"),304,347 if screen=="connect" else 485,540,43,"",true)
		button("back","Назад",304,400 if screen=="connect" else 538,540)
	elif screen=="settings":
		var k=g.settings
		var i=0
		for row in [["fov","Угол обзора",str(roundi(k.fov))+"°"],["sensitivity","Чувствительность","%.1f"%k.sensitivity],["volume","Громкость",str(k.volume)+"%"],["retro","Фильтр PS1",yn(k.retro)],["screen","Во весь экран",yn(k.screen)],["bob","Покачивание",yn(k.bob)],["fx","Эффекты движения и снег",yn(k.fx)]]:
			button(row[0],row[1],304,105+i*47,540,40,"<   "+row[2]+"   >")
			i+=1
		button("controls","Назначение клавиш",304,457,540)
		button("back","Готово",304,528,540,42,"",true)
	elif screen=="controls":
		for i in g.prefs.keys.size():
			button("key"+str(i),g.prefs.labels[i],304,89+i*31,540,28,"Нажмите…" if binding==i else g.prefs.key(i))
		txt("1–3 / колесо   Предмет    •    ПКМ   Прицел    •    Esc   Меню",308,547,15,soft)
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
		txt("%s   ·   %d с"%[g.net.stage,seconds],306,202,18,soft)
		button("leave","Отмена",304,555,540)
	elif screen=="lobby":
		txt((g.arena.level.title if g.arena.level and !g.arena.front else g.Arena.titles[g.arena.index])+"   /   "+g.rules.titles[g.rules.mode],307,118,19,blue)
		txt("Игроки    %d / %d      •      UDP  %d"%[g.players.size(),g.capacity,g.net.port],307,148,16,soft)
		var y=178
		for p in g.players.values():
			txt(p.nick,314,y,18,snow if g.rules.mode==3 else teams[p.team])
			if g.rules.mode!=3:right(Lobby.teams[p.team],826,y,18,teams[p.team])
			y+=24
		if g.net.server:
			button("again","Начать матч",304,496,540,43,"",true)
			host_address()
		else:txt("Ожидание старта от ведущего",310,521,18,soft)
		button("leave","Выйти",304,555,540)

func host_address():
	var web=g.net.internet
	var current=g.net.addresses[address_idx]
	var addr=Lobby.Address.format(current[1],g.net.port)
	var label=current[0]+("   ›" if g.net.addresses.size()>1 else "")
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
		button("internet",web.error if web.error!="" else "Игра через интернет   ·   UPnP",304,450,540,36)

func yn(b):return "Вкл" if b else "Выкл"

func _draw():
	rows.clear()
	zones.clear()
	if screen=="home":home()
	elif screen=="end":board(true)
	elif active:
		var p=g.players.get(g.net.local)
		if p:
			hud(p)
			if radial:draw_radial(p)
			elif g.prefs.held(11):board(false)
	else:options()
	if g.msg!="":
		panel(278,1,595,33,ink)
		mid(g.msg,576,24,17,gold)

func board(done):
	panel(217,54,718,537,shade)
	var head="ТАБЛИЦА"
	if done:head="ПОБЕДА  /  "+Lobby.teams[g.rules.winner].to_upper() if g.rules.winner<2 else "НИЧЬЯ"
	mid(head,576,109,31,gold,heavy)
	txt("ИМЯ",259,154,15,soft)
	right("ОЧКИ       ВЫБЫТИЯ       ПИНГ",891,154,15,soft)
	var y=188
	for t in 2:
		for p in g.players.values():
			if p.team!=t:continue
			txt(p.nick+("  /  ВЫ" if p.uid==g.net.local else ""),259,y,18,teams[t])
			right(p.kills,675,y)
			right(p.deaths,791,y)
			right("БОТ" if p.uid<0 else str(p.ping),889,y)
			y+=32
	if done:
		mid("Следующий матч через %d с"%ceili(g.remaining),576,530,18,soft)
		button("leave","В главное меню",443,541,264,37)

func world_tag(pos,s,col):
	var cam=g.view.camera
	if cam.is_position_behind(pos):return
	var pt=cam.unproject_position(pos)
	if pt.x<20 or pt.x>1132 or pt.y<64 or pt.y>550:return
	var w=font.get_string_size(str(s),HORIZONTAL_ALIGNMENT_LEFT,-1,14).x+14
	panel(pt.x-w/2,pt.y-15,w,21,shade)
	mid(s,pt.x,pt.y+1,14,col)

func attack_hud(_p,r):
	var s=r.assault
	for i in s.progress.size():
		var z=s.current().zones[i]
		if s.status[i]!=s.DONE and s.eligible(z):
			world_tag(s.sectors[s.sector][i]+Vector3.UP,z.label(),gold)

func hud(local):
	var r=g.rules
	var v=g.view
	var p=g.players.get(v.watching,local)
	var k=g.prefs
	var speed=Vector2(p.velocity.x,p.velocity.z).length()
	if v.hurt_time>0:
		var forward=Vector2.UP.rotated(v.dmg_dir)
		var base=Vector2(576,324)+forward*66
		var cross=forward.orthogonal()*11
		draw_colored_polygon(PackedVector2Array([base+cross,base+forward*13,base-cross]),red)
		for j in 2:
			panel(0,j*640,1152,8,Color(1,.15,.19,v.hurt_time*2))
	if g.settings.fx and speed>11:
		for j in 28:
			var vec=Vector2(629,0).rotated(j*TAU/28)*Vector2(1,.55)
			line(Vector2(576,324)+vec,Vector2(576,324)+vec*.79,Color(1,1,1,.27),2)
	for other in g.players.values():
		if other.team==p.team and other!=p and (other.hp>0 or r.mode==2):
			var pos=other.position+other.smooth+Vector3.UP*2.26
			if other.hp<=0:
				world_tag(pos,k.key(9)+"  "+str(int(other.rescue*66))+"%",teams[p.team])
			elif !v.camera.is_position_behind(pos):
				var xy=v.camera.unproject_position(pos)
				if xy.distance_to(Vector2(576,324))<115 or p.kind==2:
					world_tag(pos,other.nick+("  +"+str(other.hp) if p.kind==2 else ""),teams[p.team])
				elif xy.y>62 and xy.y<545:
					var pts=PackedVector2Array([xy+Vector2(-5,-4),xy+Vector2(5,-4),xy+Vector2(0,3)])
					draw_colored_polygon(pts,teams[p.team])
	if r.mode==1:
		if p.uid in r.flags:
			panel(34,481,147,24,shade)
			txt("СНЕГОВИК",46,499,15,gold,heavy)
		for t in 2:
			var at=r.bases[t]+Vector3.UP*2.3
			if g.players.has(r.flags[t]):at=g.players[r.flags[t]].eye()+Vector3.UP*1.16
			world_tag(at,"СНЕГОВИК",teams[t])
	if r.mode==3:attack_hud(p,r)
	else:
		if r.mode==4 and r.prep<=0:
			world_tag(r.point()+Vector3.UP*2,"ЦЕНТР",gold)
			panel(479,68,192,9,ink)
			panel(479,68,192*absf(r.zone),9,red if r.zone>0 else blue)
		panel(477,15,198,36,shade)
		panel(477,15,47,36,red)
		panel(628,15,47,36,blue)
		mid(r.scores[0],500,41,21,ink,heavy)
		mid(r.scores[1],652,41,21,ink,heavy)
		var seconds=ceili(maxf(0,r.time))
		mid("%02d:%02d"%[floori(seconds/60.),seconds%60],576,40,19,snow,heavy)
	var i=0
	for entry in feed:
		var w=font.get_string_size(entry[0],HORIZONTAL_ALIGNMENT_LEFT,-1,15).x+21
		panel(1130-w,20+i*26,w,23,shade)
		right(entry[0],1121,37+i*26,15,snow)
		i+=1
	panel(23,567,156,58,shade)
	panel(23,567,156,3,teams[p.team])
	txt("+",37,606,28,teams[p.team],heavy)
	txt(p.hp,72,606,32,snow,heavy)
	for j in 10:panel(38+13*j,614,10,4,teams[p.team] if p.hp>j*10 else Color("425071"))
	panel(907,567,222,58,shade)
	var col=C.color(p.kind)
	panel(907,567,222,3,col)
	draw_circle(Vector2(926,587),7,col)
	txt(C.names[p.kind],941,592,14,col)
	right("Слоты  %d/2"%(p.owned.size()-1),1115,592,14,soft)
	txt(C.items[p.slot].title,919,615,17,snow,heavy)
	var ammo=str(p.available()) if p.slot==7 else "%d / %d"%[p.available(),p.bag[p.kind]]
	right(ammo,1116,612,17,snow,heavy)
	if g.net.online or g.arena.index==3:
		panel(24,18,142,24,shade)
		txt("%.1f м/с   •   %d мс"%[speed,p.ping],35,35,14,soft)
	var statuses={"cold":"МОРОЗ","lemon":"ЖЁЛТЫЙ","shield":"ЗАЩИТА"}
	i=0
	for st in p.effects.times:
		panel(36,522-30*i,168,26,shade)
		var hue={"cold":C.color(4),"lemon":C.color(3),"shield":blue}[st]
		panel(36,522-30*i,4,26,hue)
		txt(statuses[st]+"  %.1f"%p.effects.times[st],47,541-i*30,15,hue)
		i+=1
	if local.hp<=0:
		var waiting="Возврат через %d с"%ceili(local.wait) if local.wait>0 else ("Заморозка" if r.mode==2 else "До нового раунда")
		if r.mode==3 and local.team==r.assault.attack and r.assault.lives==0:waiting="Резерв исчерпан"
		if p!=local:
			panel(366,557,420,58,shade)
			mid("Наблюдение   ·   "+p.nick,576,579,17,gold)
			var can_switch=g.players.values().any(func(mate):return mate!=p and mate.hp>0 and mate.team==local.team)
			mid(waiting+("    ·    ЛКМ / ПКМ   сменить" if can_switch else ""),576,602,15,snow)
		else:
			panel(457,499,238,32,shade)
			mid(waiting,576,521,16,snow)
	else:
		var center=Vector2(576,324)
		var mark=Vector2.ZERO
		if active and p.slot==7 and p.wind_ticks>=p.WIND_MIN and !v.guide.is_empty():
			mark=Guide.paint(self,v.camera,v.guide,p.wind_ticks)
		var offset=5.+v.aim*2.
		if v.aim>.5:
			draw_circle(center,3.2,ink,true,-1,true)
			draw_circle(center,2.,gold,true,-1,true)
		for j in 4:
			var dir=Vector2.UP.rotated(j*PI/2)
			if mark==Vector2.ZERO:
				line(center+dir*offset,center+dir*(12.-v.aim*1.5),ink,4.-v.aim)
				line(center+dir*offset,center+dir*(11.-v.aim),snow,2.-v.aim)
			if v.hit_time>0:
				dir=dir.rotated(PI/4)
				var d=7+v.hit_time*24
				line(center+dir*d,center+dir*(d+8),ink,5)
				line(center+dir*d,center+dir*(d+8),gold,3)
		if p.slot==7 and p.wind_ticks>=p.WIND_MIN and !p.released:
			var power=p.strength()
			if mark!=Vector2.ZERO:center=mark+Vector2.DOWN*13.
			draw_arc(center,20,.62,PI-.62,20,ink,5)
			draw_arc(center,20,.62,.62+(PI-1.24)*maxf(.015,power),20,gold if power>=1 else snow,3)
		if p.refill>0:
			var duration=.72+C.items[p.slot].capacity*.019
			panel(891,552,239,4,ink)
			panel(891,552,maxf(.01,239*(1-clampf(p.refill/duration,0,1))),4,blue)
		if g.arena.level and p.motion.transit.near_line(p.position)>=0:
			right(k.key(9)+"   Зиплайн",1112,508,16,snow)
		var pile=g.arena.drift_at(p.position)
		if pile>=0 and (g.loot.drops.has(pile) or g.loot.timers[pile]<=0):
			var label="Сугроб"
			var source=g.arena.level.piles[pile] if g.arena.level and !g.arena.front else null
			if source and source.access!=0 and source.access!=p.team+1:return
			if source and source.kind=="snow":label="Снежки"
			if source and source.kind=="item":label=C.items[source.item_id].title
			if g.loot.drops.has(pile):
				var found=g.loot.drops[pile]
				label=C.items[found].title
				if found in p.owned:label+=" · есть"
				elif p.owned.size()==3:label="Выбери слот" if p.slot==7 else "Заменить · "+label
			panel(862,519,267,30,shade)
			right(k.key(10)+"   "+label,1112,540,16,snow)
			if p.collect>0:panel(862,546,267.*p.collect/(source.settings.search_ticks if source else 30.),3,gold)
	if r.prep>0 and r.mode!=3:
		panel(475,65,194,27,shade)
		mid("Подготовка    ·    %d с"%ceili(r.prep),576,84,15,gold)

func reset_radial():
	reload_time=-1.
	radial=false
	choice=-1
	cursor=Vector2.ZERO

func draw_radial(p):
	var origin=Vector2(576,324)
	for i in 6:
		var pos=origin+Vector2.UP.rotated(i*TAU/6.)*99.
		var valid=p.bag[i]>0
		draw_circle(pos,34.,gold if i==choice else shade)
		draw_circle(pos,31.,ink)
		draw_circle(pos-Vector2(0,10),10.,C.color(i) if valid else Color("4c5869"))
		mid(p.bag[i],pos.x,pos.y+19,16,snow if valid else soft,heavy)
	if choice>=0:
		panel(526,310,100,28,ink)
		mid(C.names[choice],576,330,16,C.color(choice))
	draw_circle(origin+cursor,4.,snow)

func back():
	g.msg=""
	if editing!="":
		editing=""
		g.prefs.write()
	elif binding>=0:binding=-1
	elif screen=="home":return
	elif screen=="controls":show_page("settings")
	elif screen=="pause":show_page("play")
	elif screen=="play":show_page("pause")
	elif screen in ["lobby","end","joining"]:g.leave()
	elif g.phase=="play":show_page("pause")
	else:show_page("home")

func choose(action,dir=1):
	g.msg=""
	g.audio.fx("click")
	if action in ["settings","controls","practice","create","connect"]:
		if action=="practice":
			g.chosen_map=3
			g.chosen_mode=0
			g.bot_count=3
		if action=="create":
			g.bot_count=0
			g.chosen_mode=3
			g.chosen_map=4
		show_page(action)
		return
	if action.begins_with("key"):
		binding=int(action.substr(3))
		return
	var s=g.settings
	match action:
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
			g.chosen_map=4
			g.chosen_mode=3
			g.bot_count=9
			Lobby.begin(g,"practice")
		"quit":g.shutdown()
		"begin":Lobby.begin(g,screen)
		"back":back()
		"resume":show_page("play")
		"again":g.start()
		"leave":g.leave()
		"map":
			g.chosen_map=posmod(g.chosen_map+dir,5)
			if g.chosen_map==4:g.chosen_mode=3
			elif g.chosen_mode==3:g.chosen_mode=0
		"mode":
			g.chosen_mode=posmod(g.chosen_mode+dir,5)
			if g.chosen_mode==3:g.chosen_map=4
			elif g.chosen_map==4:g.chosen_map=0
		"level":g.difficulty=posmod(g.difficulty+dir,3)
		"bots":g.bot_count=posmod(g.bot_count+dir,10)
		"team":s.team=posmod(s.team+1+dir,3)-1
		"nick","port","ip":
			editing=action
			fresh=true
		"fx","screen","retro","bob":s[action]=!s[action]
		"volume":s.volume=clampi(s.volume+dir*5,0,100)
		"sensitivity":s.sensitivity=clampf(s.sensitivity+dir*.2,.2,9)
		"fov":s.fov=clampf(s.fov+dir*3,55,110)
	if action in ["fx","screen","retro","bob","volume","sensitivity","fov","team"]:
		g.prefs.apply(g)
		g.prefs.write()

func _notification(what):
	if what==NOTIFICATION_APPLICATION_FOCUS_OUT and active and g and !g.probe:
		show_page("pause")

func _input(e):
	if active:
		var current=g.players.get(g.net.local)
		if current and current.hp<=0 and e is InputEventMouseButton:
			if e.pressed and e.button_index in [MOUSE_BUTTON_LEFT,MOUSE_BUTTON_RIGHT,MOUSE_BUTTON_WHEEL_UP,MOUSE_BUTTON_WHEEL_DOWN]:
				g.view.select_ally(1 if e.button_index in [MOUSE_BUTTON_LEFT,MOUSE_BUTTON_WHEEL_DOWN] else -1)
				if e.button_index==MOUSE_BUTTON_LEFT:suppress_click=true
			return
		var is_key=e is InputEventKey and !e.echo and e.physical_keycode==g.prefs.keys[8]
		var is_mouse=e is InputEventMouseButton and e.button_index==1 and g.prefs.keys[8]==0
		if (is_key or is_mouse) and current and current.hp>0:
			if e.pressed:
				if reload_time<0:reload_time=0.
			elif reload_time>=0:
				if !radial:
					if current.slot!=7:g.local_cmd[6]=8
				elif choice>=0 and current.bag[choice]>0:g.local_cmd[6]=choice+2
				reset_radial()
			return
		if radial and e is InputEventMouseMotion:
			cursor=(cursor+e.relative).limit_length(94.)
			choice=posmod(roundi(Vector2.UP.angle_to(cursor)*6./TAU),6) if cursor.length()>16 else -1
			if choice>=0 and current.bag[choice]==0:choice=-1
			return
		if radial and e is InputEventMouseButton:return
	if active and e is InputEventMouseButton and e.button_index==MOUSE_BUTTON_RIGHT:
		var local=g.players.get(g.net.local)
		aiming=e.pressed and local!=null and local.hp>0 and local.slot!=7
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
		if kb and !e.echo and e.keycode>=KEY_1 and e.keycode<=KEY_3:
			var idx_slot=e.keycode-KEY_1
			if idx_slot<p.owned.size():g.local_cmd[5]=p.owned[idx_slot]
			return
		if mouse and e.button_index in [4,5]:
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
	if rows.is_empty() or idx>=rows.size():return
	if motion or mouse:
		if mouse:editing=""
		for i in zones.size():
			if zones[i].has_point(e.position):
				idx=i
				if mouse:choose(rows[i],-1 if e.button_index in [2,5] else 1)
				break
	if kb:
		if e.keycode in [KEY_UP,KEY_DOWN]:
			idx=posmod(idx+(1 if e.keycode==KEY_DOWN else -1),rows.size())
		elif e.keycode in [KEY_ENTER,KEY_LEFT,KEY_RIGHT] and !e.echo:
			choose(rows[idx],-1 if e.keycode==KEY_LEFT else 1)
