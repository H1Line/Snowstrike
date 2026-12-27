extends RefCounted

# The indices are the network mode IDs in GameModes/rules.gd.
const ORDER=[3,5,0,1,2,4]
const ASSAULT_PORTRAIT=preload("res://Assets/modes/assault.png")
const COVERS=[
	preload("res://Assets/modes/battle.png"),
	preload("res://Assets/modes/snowman.png"),
	preload("res://Assets/modes/freeze.png"),
	preload("res://Assets/modes/assault_wide.png"),
	preload("res://Assets/modes/league.png"),
	preload("res://Assets/modes/mega.png")
]
const COLORS=[Color("ff9766"),Color("66f2bd"),Color("77eaff"),Color("ffcc68"),Color("c4a0ff"),Color("92f7ee")]
const OBJECTIVES=[
	"Наберите 25 устранений раньше соперников.",
	"Принесите вражеского снеговика на свою базу трижды.",
	"Заморозьте всю команду соперников и спасайте своих.",
	"Захватывайте сектора по очереди или сдерживайте наступление.",
	"Удерживайте центр или устраните соперников. Игра до трёх побед.",
	"Тестовый полигон некого доктора Хуа"
]
const ARENAS=preload("res://Networking/matchmaking.gd").ARENAS
const LOCATIONS=["Двор","Снежная крепость","Полярная станция","Микрорайон","Двор","Окраина"]
const SCREENS=["modes","matches","search"]
var u
var f
var selected=3
var modes_from="home"
var status=preload("res://Networking/match_status.gd").new()

func setup(ui):
	u=ui
	f=u.front
	var saved=u.g.settings.mode
	if saved is int and saved in ORDER:selected=saved

func badge(id,x,y,scale_factor=1.):
	u.draw_set_transform(Vector2(x,y),0,Vector2.ONE*scale_factor)
	var col=COLORS[id]
	var dark=f.NAVY
	u.draw_circle(Vector2.ZERO,19,Color("151515f7"),true,-1,true)
	match id:
		0:
			u.draw_arc(Vector2.ZERO,9,0,TAU,32,col,2.4,true)
			u.draw_circle(Vector2.ZERO,3,col)
			for i in 4:
				var p=Vector2.from_angle(PI*.5*i)
				u.line(p*7,p*14,col,2.4)
		1:
			u.draw_circle(Vector2(0,5),7.5,col,true,-1,true)
			u.draw_circle(Vector2(0,-5),6.5,col,true,-1,true)
			for i in [-2,2]:u.draw_circle(Vector2(i,-5),1.25,dark)
			u.line(Vector2(-6,0),Vector2(6,0),dark,2)
			u.line(Vector2(-8,-10),Vector2(8,-10),col,2)
		2:
			for i in 6:
				var p=Vector2.from_angle(PI*i/3+PI*.5)
				var a=p.orthogonal()
				u.line(Vector2.ZERO,p*14,col,2)
				for s in [-1,1]:u.line(p*7,p*10+a*4*s,col,2)
		3:
			u.line(Vector2(-7,-12),Vector2(-7,12),col,2.5)
			u.draw_colored_polygon([Vector2(-6,-11),Vector2(11,-11),Vector2(6,-5),Vector2(11,1),Vector2(-6,1)],col)
			u.line(Vector2(-11,11),Vector2(1,11),col,2.5)
		4:
			u.draw_polyline([Vector2(-5,-7),Vector2(-11,-7),Vector2(-9,0),Vector2(0,4),Vector2(9,0),Vector2(11,-7),Vector2(5,-7)],col,2.,true)
			u.draw_colored_polygon([Vector2(-7,-10),Vector2(7,-10),Vector2(5,1),Vector2(0,6),Vector2(-5,1)],col)
			u.line(Vector2(0,3),Vector2(0,11),col,3.)
			u.line(Vector2(-6,11),Vector2(6,11),col,2.5)
		5:
			for i in [-1,0,1]:
				var p=Vector2(i*9,abs(i)*4-4)
				u.draw_circle(p,3.5,col,true,-1,true)
				u.line(p+Vector2(-3,6),p+Vector2(3,6),col,3.)
	u.draw_set_transform(Vector2.ZERO)

func home():
	var over=f.hit("matches",630,529,206,70)
	f.plate(630,534,206,70,Color("aa5629"),12)
	f.plate(630,529,206,70,Color("ffd582") if over else f.SUN,12)
	f.mid("ИГРАТЬ",717,574,27,f.NAVY,true)
	f.arrows(797,564,f.NAVY)
	var hot=f.hit("modes",316,529,304,70)
	f.plate(316,534,304,70,Color("131313"),12)
	f.plate(316,529,304,70,f.ICE if hot else f.EDGE,12)
	f.plate(318,531,300,66,Color("414141") if hot else f.NAVY,10)
	badge(selected,350,564,1.2)
	f.label("РЕЖИМ",385,556,13,COLORS[selected],true)
	f.label(u.g.rules.titles[selected],385,580,16,f.WHITE,true)
	u.draw_polyline([Vector2(582,549),Vector2(588,554),Vector2(594,549)],f.ICE,2.2,true)

func header(title):
	u.panel(0,0,1152,648,Color("131313"))
	u.draw_polygon([Vector2.ZERO,Vector2(1152,0),Vector2(1152,648),Vector2(0,648)],[Color("404040ca"),Color("3434346a"),Color("15151532"),Color("15151532")])
	for i in 12:u.line(Vector2(i*110+120,0),Vector2(i*110-260,648),Color("4e4e4e08"),1)
	f.label(title,49,78,34,f.WHITE,true)

func back_button():
	var hot=f.hit("back",955,41,147,42)
	f.plate(955,41,147,42,f.TILE if hot else f.NAVY)
	f.label("Назад",974,68,16,f.ICE if hot else f.DIM,true)
	f.plate(1040,49,51,26,f.EDGE,4)
	f.mid("ESC",1065,67,13,f.WHITE,true)

func cover(id,x,y,w,h,focus=false,marked=false):
	var tall=h>w
	var accent=COLORS[id]
	var border=f.WHITE if focus else (f.SUN if marked else f.EDGE)
	var line=3 if focus or marked else 1
	f.plate(x,y+5,w,h,Color("09090989"),11)
	f.plate(x,y,w,h,border,11)
	var cut=10
	x+=line
	y+=line
	w-=2*line
	h-=2*line
	var points=PackedVector2Array([Vector2(cut,0),Vector2(w,0),Vector2(w,h-cut),Vector2(w-cut,h),Vector2(0,h),Vector2(0,cut)])
	var uv=PackedVector2Array()
	for i in points.size():
		var p=points[i]/Vector2(w,h)
		uv.append((p-Vector2(.5,.5))*(.96 if focus else 1.)+Vector2(.5,.5))
		points[i]+=Vector2(x,y)
	u.draw_colored_polygon(points,Color.WHITE,uv,ASSAULT_PORTRAIT if tall else COVERS[id])
	var depth=132 if tall else 78
	var bottom=y+h
	var base=Color("121212")
	var shade=base.lerp(accent,.24)
	u.draw_polygon([Vector2(x,bottom-depth),Vector2(x+w,bottom-depth),Vector2(x+w,bottom-cut),Vector2(x+w-cut,bottom),Vector2(x,bottom)],[Color(shade,0),Color(shade,0),base,base,base])
	f.plate(x,bottom-(91 if tall else 51),w,91 if tall else 51,Color("151515e6"),cut)
	if tall:
		var title_at=Vector2(x+w-139,y+32)
		u.draw_string_outline(u.heavy,title_at,"SNOWSTRIKE",HORIZONTAL_ALIGNMENT_LEFT,-1,16,5,Color("282828"))
		u.draw_string(u.heavy,title_at,"SNOWSTRIKE",HORIZONTAL_ALIGNMENT_LEFT,-1,16,f.WHITE)
		badge(id,x+37,bottom-45,1.27)
		f.label("НАСТУПЛЕНИЕ",x+75,bottom-49,22,accent,true)
		f.label("И ОБОРОНА",x+75,bottom-23,22,f.WHITE,true)
	else:
		badge(id,x+29,bottom-25,.94)
		var title=u.g.rules.titles[id].to_upper()
		var size=18
		while size>14 and u.heavy.get_string_size(title,HORIZONTAL_ALIGNMENT_LEFT,-1,size).x>w-71:size-=1
		f.label(title,x+56,bottom-19,size,f.WHITE,true)
	if marked:
		f.plate(x+12,y+12,115,29,f.SUN,6)
		u.draw_polyline([Vector2(x+23,y+26),Vector2(x+28,y+31),Vector2(x+37,y+21)],f.NAVY,2.8,true)
		f.label("ВЫБРАН",x+46,y+31,13,f.NAVY,true)

func modes():
	header("Выбор режима")
	var focus=selected
	for n in ORDER.size():
		var id=ORDER[n]
		var x=50+n%3*356
		var y=114 if n<3 else 326
		var w=340
		var h=196
		var hot=f.hit("pick/"+str(id),x,y,w,h)
		if hot:focus=id
		cover(id,x,y,w,h,hot,selected==id)
	back_button()
	badge(focus,72,576,1.13)
	var location=LOCATIONS[focus].to_upper()
	var width=u.heavy.get_string_size(location,HORIZONTAL_ALIGNMENT_LEFT,-1,14).x
	f.label(location,106,571,14,COLORS[focus],true)
	f.plate(118+width,553,74,24,f.TILE,4)
	f.mid("10 × 10" if focus==5 else "5 × 5",155+width,571,14,f.WHITE,true)
	f.label(OBJECTIVES[focus],106,597,17,f.WHITE)
	f.plate(929,562,71,29,f.TILE,4)
	f.mid("ENTER",964,582,13,f.WHITE,true)
	f.label("Выбрать",1012,582,16,f.DIM,true)

func matches():
	var searching=u.screen=="search"
	header("Матчмейкинг" if searching else "Играть")
	var g=u.g
	var online=status.available
	var h=408 if selected==3 else 196
	var w=320 if selected==3 else 350
	var x=490-w
	var focus=!searching and f.hit("modes",x,131,w,h+40)
	cover(selected,x,131,w,h,focus)
	if !searching:
		f.label("Сменить режим",x+2,131+h+30,15,f.ICE if focus else f.DIM,true)
		f.arrows(x+158,131+h+24,f.ICE)
		if selected!=3:
			f.label(LOCATIONS[selected].to_upper(),142,426,16,COLORS[selected],true)
			u.draw_multiline_string(u.font,Vector2(142,456),OBJECTIVES[selected],HORIZONTAL_ALIGNMENT_LEFT,345,17,-1,Color("dfecff"))
	f.box(524,131,484,408)
	if searching:
		var solo=g.accounts and g.accounts.solo
		f.mid("Матч с ботами" if solo else "Поиск игроков",766,214,25,f.WHITE,true)
		f.mid(g.rules.titles[selected],766,253,17,COLORS[selected],true)
		f.mid(("10 × 10" if selected==5 else "5 × 5") if solo else "%d из %d"%[g.net.found,g.net.needed],766,337,39,f.WHITE,true)
		f.bar(594,361,344,float(g.net.found)/g.net.needed,f.ICE)
		var status="Ждём свободный матч" if g.net.busy else "Собираем команды"
		f.mid("Подключаемся…" if g.net.joining else status,766,408,16,f.DIM)
		f.action("cancel_search","Отменить поиск",556,458,420,48)
	else:
		f.label("Матчмейкинг",555,179,23,f.WHITE,true)
		if online:
			f.action("queue","Начать поиск",556,198,420,51,true)
		else:
			f.plate(556,198,420,51,Color("1f1f1f"))
			u.draw_circle(Vector2(581,223),4.5,f.SUN)
			f.label("Сервер временно недоступен" if status.checked else "Проверяем сервер…",598,229,17,f.DIM)
		f.label("Частный матч",555,306,23,f.WHITE,true)
		f.action("create","Создать",556,325,204,49)
		f.action("connect","Подключиться",772,325,204,49)
		u.line(Vector2(556,413),Vector2(976,413),f.EDGE,1)
		f.label("ОДИНОЧНАЯ ИГРА",556,446,14,f.DIM,true)
		f.action("quick","Матч с ботами",556,460,204,44)
		f.action("practice","Тренировка",772,460,204,44)
		back_button()

func handle(key):
	match key:
		"modes":
			modes_from=u.screen
			u.show_page(key)
		"matches":u.show_page(key)
		"cancel_search":u.back()
		"queue":
			if status.available:
				if u.g.accounts:u.g.accounts.join(false)
				else:u.Lobby.begin(u.g,"queue")
		_:
			if !key.begins_with("pick/"):return false
			selected=int(key.substr(5))
			u.g.settings.mode=selected
			u.g.prefs.write()
			u.show_page(modes_from)
	return true

func navigation(key):
	if u.screen=="home" and u.rows[u.idx] in ["matches","modes"] and key in [KEY_LEFT,KEY_RIGHT]:
		u.idx=u.rows.find("modes" if key==KEY_LEFT else "matches")
		return true
	if u.screen not in SCREENS:return false
	if key==KEY_TAB:
		u.idx=posmod(u.idx+(-1 if Input.is_key_pressed(KEY_SHIFT) else 1),u.rows.size())
		return true
	var dir={KEY_LEFT:Vector2.LEFT,KEY_RIGHT:Vector2.RIGHT,KEY_UP:Vector2.UP,KEY_DOWN:Vector2.DOWN}.get(key)
	if dir==null:return false
	# Prefer controls in the same row or column on the keyboard.
	var origin=u.zones[u.idx].get_center()
	var best=INF
	var next=u.idx
	for i in u.zones.size():
		var delta=u.zones[i].get_center()-origin
		if delta.dot(dir)<1:continue
		var dist=delta.dot(dir)+absf(delta.cross(dir))*2.
		if dist<best:
			best=dist
			next=i
	u.idx=next
	return true
