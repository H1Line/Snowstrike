extends RefCounted

const C=preload("res://Inventory/catalog.gd")
const Hands=preload("res://Player/hands.gd")
const Kit=preload("res://Assets/kit.gd")
const PAGES=["home","loadout","gear","gadgets","craft","jobs"]
const LABELS=["Главная","Снаряжение","Оружие","Гаджеты","Снежки","Задания"]
const INFO=["Базовый","Усиленный удар","Лечение","Урон со временем","Замедляет цель","Дымовая завеса","Рикошет","Камень внутри","Телепортация","Взрыв","Вторичные взрывы"]
const DESC=[
	"Всегда под рукой. Запас бесконечный.",
	"Наносит на 22% больше урона и пробивает мягкие укрытия.",
	"Восстанавливает здоровье.",
	"Наносит урон при попадании и ещё несколько секунд после него.",
	"Ненадолго замедляет соперника.",
	"Снежная завеса радиусом 5 м на 3,2 с. Только бросок рукой.",
	"До четырёх раз отскакивает от стен и игроков. При каждом отскоке теряет скорость.",
	"Устраняет соперника одним попаданием. Бросай рукой или заряжай в Самонаводчик.",
	"Переносит к месту попадания или меняет тебя местами с игроком. Только рукой.",
	"Взрыв при контакте. Снимает 50 ОЗ в радиусе 5 м. Только бросок рукой.",
	"Взрыв на 50 ОЗ в радиусе 5 м. В пределах 2 м падают и взрываются осколки. Только рукой."
]
const TYPE=["Пистолет","Автомат","Пистолет-пулемёт","Дробовой","Дальнобойный","Пулемётный","Навесной","","Снайперская винтовка"]
const TEAM_BASE=Color("101c32")
const NAVY=Color("1b1b1b")
const PLATE=Color("272727")
const TILE=Color("363636")
const EDGE=Color("505050")
const WHITE=Color("f6f9ff")
const DIM=Color("b1c8df")
const ICE=Color("68dbff")
const SUN=Color("ffb448")
const GREEN=Color("78eab9")
var u
var profile
var previews={}
var silhouettes={}
var reel=preload("res://UI/case_reel.gd").new()
var gun=0
var device=C.GUIDED
var kind=1
var selected_slot=2
var note=""
var until=0
var next_refresh=0

func icon_model(id):
	match id:
		C.TURRET:return "front/sentry_head"
		C.FORT:return "front/igloo"
	return C.items[id].model

func setup(ui):
	u=ui
	profile=u.g.net.career
	for i in profile.PRICE.keys()+C.GADGETS+[C.ICICLE]:preview(icon_model(i),false)
	for i in C.FRAG+1:preview("orb"+str(i),true)
	preview("front/chest",true)
	for k in [0]+profile.SPECIAL:preview_hand(k)

# Render the actual game meshes once. Variants that use the same mesh share a texture.
func preview_viewport(model,round_item):
	var viewport=SubViewport.new()
	viewport.size=Vector2i(264 if round_item else 512,264)
	viewport.own_world_3d=true
	viewport.transparent_bg=true
	viewport.render_target_update_mode=SubViewport.UPDATE_ONCE
	viewport.msaa_3d=Viewport.MSAA_4X
	u.add_child(viewport)
	previews[model]=viewport.get_texture()
	return viewport

func preview(model,round_item):
	if previews.has(model):return
	var viewport=preview_viewport(model,round_item)
	var obj=Kit.model(model,viewport)
	if model=="front/sentry_head":Kit.model("front/sentry_base",obj)
	if model=="front/igloo":obj.rotation.y=1.36
	var camera=Camera3D.new()
	viewport.add_child(camera)
	camera.projection=Camera3D.PROJECTION_ORTHOGONAL
	camera.position=Vector3(2,1.0,3) if round_item else Vector3(3,1.15,-1.15)
	camera.look_at(Vector3.ZERO)
	if !round_item:camera.rotate_object_local(Vector3.BACK,-.19)
	var bounds=AABB()
	var first=true
	for mesh in obj.find_children("*","MeshInstance3D",true,false):
		# Project the actual vertices. A rotated bounding box includes empty
		# corners above the barrel and shifts the visible gun off centre.
		var to_view=camera.global_transform.affine_inverse()*mesh.global_transform
		if round_item:
			var box=to_view*mesh.get_aabb()
			bounds=box if first else bounds.merge(box)
			first=false
			continue
		for surface in mesh.mesh.get_surface_count():
			for vertex in mesh.mesh.surface_get_arrays(surface)[Mesh.ARRAY_VERTEX]:
				var point=to_view*vertex
				bounds=AABB(point,Vector3.ZERO) if first else bounds.expand(point)
				first=false
	var center=bounds.get_center()
	camera.position+=camera.basis*Vector3(center.x,center.y,0)
	camera.size=maxf(bounds.size.y,bounds.size.x*viewport.size.y/viewport.size.x)*1.03

	silhouettes[model]=Vector2(bounds.size.x,bounds.size.y)*viewport.size.y/camera.size

func art(model,x,y,w,h,fit=false):
	var tex=previews[model]
	var sz=tex.get_size()
	var extent=silhouettes[model] if fit else sz
	sz*=minf(w/extent.x,h/extent.y)
	var rect=Rect2(Vector2(x,y)-sz*.5,sz)
	u.draw_texture_rect(tex,Rect2(rect.position+Vector2(0,2 if fit else 4),sz),false,Color("11111180"))
	u.draw_texture_rect(tex,rect,false)

func label(t,x,y,size=17,col=WHITE,strong=false):
	u.txt(t,x,y,size,col,u.heavy if strong else u.font)
func mid(t,x,y,size=17,col=WHITE,strong=false):
	u.mid(t,x,y,size,col,u.heavy if strong else u.font)
func plate(x,y,w,h,col,cut=8):
	u.draw_colored_polygon(PackedVector2Array([Vector2(x+cut,y),Vector2(x+w,y),Vector2(x+w,y+h-cut),Vector2(x+w-cut,y+h),Vector2(x,y+h),Vector2(x,y+cut)]),col)
func box(x,y,w,h,col=PLATE):
	plate(x+3,y+5,w,h,Color("12121277"))
	plate(x,y,w,h,EDGE)
	plate(x+1,y+1,w-2,h-2,col)
func hit(action,x,y,w,h):
	u.rows.append(action)
	u.zones.append(Rect2(x,y,w,h))
	return u.idx==u.rows.size()-1
func action(key,title,x,y,w,h,primary=false,price=""):
	var over=hit(key,x,y,w,h)
	var col=Color("ffd382") if over and primary else (SUN if primary else (ICE if over else TILE))
	plate(x,y+4,w,h,Color("9b502d") if primary else Color("121212"))
	plate(x,y,w,h,col)
	if price!="":
		label(title,x+23,y+h*.5+6,18,NAVY,true)
		plate(x+w-119,y+7,105,h-14,NAVY,5)
		mid(price,x+w-67,y+h*.5+6,17,SUN,true)
	else:mid(title,x+w*.5,y+h*.5+6,18 if primary else 16,NAVY if primary or over else WHITE,true)
func crystal(x,y,r=10):
	var a=Vector2(x,y-r)
	var b=Vector2(x+r*.75,y-1)
	var c=Vector2(x,y+r)
	var d=Vector2(x-r*.75,y-1)
	var m=Vector2(x,y+2)
	u.draw_colored_polygon([a,b,c,d],ICE)
	u.draw_colored_polygon([d,a,m],Color("caffff"))
	u.draw_colored_polygon([b,c,m],Color("328be6"))
	u.draw_colored_polygon([d,c,m],Color("309dcd"))
func arrows(x,y,col):
	for i in 2:
		var a=Vector2(x+i*10,y)
		u.draw_polyline([a+Vector2(-6,-9),a+Vector2(1,0),a+Vector2(-6,9)],col,3.8,true)
func header():
	u.panel(0,0,1152,77,Color("181818"))
	u.panel(0,76,1152,2,EDGE)
	u.logo()
	var x=229
	for i in PAGES.size():
		var w=[85,130,86,96,83,93][i]
		var over=hit(PAGES[i],x,0,w,76)
		var selected=u.screen==PAGES[i]
		if over or selected:
			u.panel(x,0,w,76,TILE if selected else PLATE)
		mid(LABELS[i],x+w*.5,45,15,ICE if selected else (WHITE if over else DIM),true)
		x+=w
	plate(812,20,115,36,Color("2e2e2e"))
	mid("%d °F"%profile.fahrenheit,869,44,18,SUN,true)
	plate(936,20,108,36,TILE)
	crystal(959,38,12)
	mid(str(profile.ice),998,44,18,ICE,true)
	var hover=hit("settings",1062,11,69,55)
	plate(1070,15,51,46,ICE if hover else TILE)
	for j in 3:u.panel(1084,29+j*8,23,3,NAVY if hover else WHITE)
func bar(x,y,w,a,col):
	u.panel(x,y,w,5,Color("171717"))
	if a>0:u.panel(x,y,w*a,5,col)
func task(i,x,y,w,detail):
	var job=profile.JOBS[i]
	var count=profile.progress[i]
	var done=count>=job[1]
	var color=GREEN if done else ICE
	var objective="Устранения" if !detail and job[0].begins_with("Устранить") else job[0]
	label(objective,x,y,16 if detail else 14,WHITE,true)
	u.right("%d из %d"%[count,job[1]],x+w,y,15,color)
	bar(x,y+11,w,float(count)/job[1],color)
	if detail:
		label("+%d °F"%job[2],x,y+43,15,SUN,true)
		crystal(x+83,y+38,9)
		label("+%d"%job[3],x+97,y+43,15,ICE,true)
		if job[4]>0:
			var title="Рецепт «%s»"%C.names[job[4]]
			label(title,x+156,y+43,15,C.color(job[4]))
		if done:u.right("Готово",x+w,y+43,14,GREEN)
func home():
	# Side panels frame the existing animated character.
	for side in [0,1]:
		var x=1152*side
		var b=x+410*(1-2*side)
		u.draw_polygon([Vector2(x,77),Vector2(b,77),Vector2(b,648),Vector2(x,648)],[Color("16161687"),Color("16161600"),Color("16161600"),Color("16161687")])
	u.draw_polygon([Vector2(0,484),Vector2(1152,484),Vector2(1152,648),Vector2(0,648)],[Color("16161600"),Color("16161600"),Color("161616de"),Color("161616de")])
	box(34,176,302,240)
	label("ЕЖЕДНЕВНЫЕ",54,208,16,ICE,true)
	u.right("%d из 3"%completed(0),314,208,15,DIM)
	for i in 3:task(i,54,242+i*44,260,false)
	if hit("jobs",36,362,297,53):u.panel(36,362,297,49,TILE)
	label("Все задания",54,394,16,WHITE,true)
	arrows(293,388,ICE)
	box(816,176,302,240)
	label("МОЙ НАБОР",836,208,16,ICE,true)
	var equipped=C.equipped(profile.kit()[0])
	u.right("%d из 5"%equipped.size(),1096,208,15,DIM)
	var wheel_items=[0]+profile.kinds
	for index in C.WHEEL_SIZE:
		var x=854+index*45
		if index<wheel_items.size():art("orb"+str(wheel_items[index]),x,335,29,29)
		else:u.draw_circle(Vector2(x,335),13,EDGE,false,1.5,true)
	if hit("loadout",818,308,298,106):u.panel(818,362,298,49,TILE)
	label("Снаряжение",836,394,16,WHITE,true)
	arrows(1075,388,ICE)
	if profile.cases>0:
		action("craft","Кейсы",832,434,270,42)
		plate(1008,441,82,28,NAVY,5)
		mid(profile.cases,1049,461,15,SUN,true)
		art("front/chest",859,455,39,39)
	plate(34,124,302,38,NAVY)
	mid(u.g.settings.nick.left(16),185,149,17,WHITE,true)
	if u.g.accounts:
		var over=hit("logout",34,426,186,38)
		plate(34,426,186,38,TILE if over else NAVY)
		mid("Сменить аккаунт",127,451,15,ICE if over else DIM,true)
	u.play_menu.home()
	if hit("quit",1037,592,94,42):plate(1037,592,94,42,TILE)
	mid("Выход",1084,619,16)
	# Keep Play as the initial keyboard focus, before the slot shortcuts.
	for number in range(1,6):
		var x=[846,902,962,1022,1082][number-1]
		var focus=hit("slot/"+str(number),x-27,220,54,87)
		u.draw_set_transform(Vector2(x,254),0,Vector2.ONE*.49)
		slot_icon(number,C.at_slot(equipped,number),profile.kinds.front() if profile.kinds else 0,0,0,false,focus)
		u.draw_set_transform(Vector2.ZERO)
		mid(str(number),x,299,14,WHITE if focus else DIM,true)

func completed(start):
	var done=0
	for i in range(start,start+3):
		if profile.progress[i]>=profile.JOBS[i][1]:done+=1
	return done
func jobs():
	label("Задания",42,139,32,WHITE,true)
	u.right("Награды зачисляются в конце матча",1105,136,16,DIM)
	for n in 2:
		var x=42+n*546
		box(x,166,520,382)
		label("ЕЖЕДНЕВНЫЕ" if n==0 else "ЕЖЕНЕДЕЛЬНЫЕ",x+23,204,21,ICE if n==0 else SUN,true)
		u.right("%d из 3"%completed(3*n),x+495,204,17,DIM)
		for j in 3:
			u.panel(x+23,222+j*104,470,1,EDGE)
			task(3*n+j,x+23,258+j*104,470,true)
		label("Обновление в полночь" if n==0 else "Обновление в понедельник",x,582,16,DIM)
	label("В зачёт идут быстрые и сетевые матчи",42,620,15,ICE)
func item_card(key,title,meta,x,y,w,h,model,selected,equipped,col):
	var over=hit(key,x,y,w,h)
	plate(x,y,w,h,col if selected else (WHITE if over else EDGE))
	plate(x+2,y+2,w-4,h-4,TILE if !selected else Color("4f4f4f"))
	if equipped:
		plate(x+w-30,y+8,23,21,GREEN,4)
		mid("✓",x+w-19,y+24,14,NAVY,true)
	art(model,x+w*.5,y+h*.32,w-26,h*.47)
	mid(title,x+w*.5,y+h-35,17,WHITE,true)
	if meta is int:
		mid("Зарядов на матч",x+w*.5-17,y+h-13,14,DIM)
		plate(x+w*.5+54,y+h-30,32,23,NAVY,4)
		mid(meta,x+w*.5+70,y+h-13,14,ICE,true)
	else:mid(meta,x+w*.5,y+h-13,14,GREEN if equipped else col)
func stat(x,y,title,value,part):
	label(title,x,y,15,DIM)
	u.right(value,x+326,y,16,WHITE)
	bar(x,y+9,326,clampf(part,0,1),ICE)
# Render the actual Winter right hand once per ammo colour in orthographic view.
func preview_hand(k):
	var viewport=preview_viewport("hand"+str(k),true)
	var wrist=Node3D.new()
	viewport.add_child(wrist)
	var glove=MeshInstance3D.new()
	glove.mesh=Hands.Outfit.winter_arm("R","Mittens")
	glove.material_override=Kit.winter("Mittens",0)
	wrist.add_child(glove)
	var rig=Hands.Outfit.bind_hand(glove,"R")
	Hands.apply_grip(rig,1.,0.)
	var palm=rig.get_bone_global_pose(1).orthonormalized()
	var ball=Kit.model("orb"+str(k),wrist,palm*Hands.PALM_CENTER,0,.81)
	ball.basis=palm.basis*ball.basis
	ball.rotate_object_local(Vector3.UP,Hands.GRIP_TWIST)
	# Roll the grip so the projected cuff-to-ball axis points 45 degrees left.
	var facing=Hands.palm_frame(Vector3(-1.,.1,2.),Vector3(-.25,1.,-.4))
	var axis=facing*(ball.position-Hands.CUFF)
	wrist.basis=Basis(Vector3.BACK,PI*.75-atan2(axis.y,axis.x))*facing
	var center=wrist.basis*(ball.position+Hands.CUFF)*.5
	var camera=Camera3D.new()
	viewport.add_child(camera)
	camera.projection=Camera3D.PROJECTION_ORTHOGONAL
	camera.position=center+Vector3.BACK+Vector3.UP*.053+Vector3.RIGHT*.012
	camera.size=.515

# The editor and in-match bar share the same silhouettes and optical centres.
func slot_icon(number,id,k,x,y,selected,focus=false,large=false,team=null):
	var accent=SUN if selected else (WHITE if focus else (Color("bcafff") if number==5 else ICE))
	var edge=accent if selected or focus or number==5 else Color("9a9a9a")
	var fill=Color("494949") if selected or focus else (Color("333333") if number==5 else Color("2d2d2d"))
	if team!=null and number!=5:
		accent=team
		fill=TEAM_BASE.lerp(team,.38 if selected else .18)
		edge=team.lightened(.18) if selected else TEAM_BASE.lerp(team,.7)
	var center=Vector2(x,y)
	if number==1:
		var radius=54 if large else 38
		u.draw_circle(center,radius+2,NAVY,true,-1,true)
		u.draw_circle(center,radius,edge,true,-1,true)
		u.draw_circle(center,radius-2,fill if team!=null else Color("737373"),true,-1,true)
		art("hand"+str(k),x,y,radius*2,radius*2)
		return
	if number==5:
		var w=93 if large else 61
		var h=55 if large else 39
		var diamond=PackedVector2Array([center+Vector2(0,-h),center+Vector2(w,0),center+Vector2(0,h),center+Vector2(-w,0)])
		u.draw_colored_polygon(diamond,fill)
		diamond.append(diamond[0])
		u.draw_polyline(diamond,edge,2.5 if selected else 1.6,true)
		for side in [-1,1]:
			var tip=center+Vector2(side*(w-9),0)
			u.draw_polyline(PackedVector2Array([tip+Vector2(-side*10,-6),tip,tip+Vector2(-side*10,6)]),accent,2,true)
		if id!=-1:art(icon_model(id),x,y,w*.91,h*1.04,true)
	else:
		var w=190 if large else 92
		var h=89 if large else 62
		var cut=19 if large else 13
		u.plate(x-w*.5,y-h*.5,w,h,edge,cut)
		var inset=2 if selected or focus or u.screen=="home" else 1
		u.plate(x-w*.5+inset,y-h*.5+inset,w-2*inset,h-2*inset,fill,cut)
		if id!=-1:art(C.items[id].model,x,y,w-cut*2+2,h-15,true)
	if id==-1:mid("+" if large else "–",x,y+(9 if large else 6),30 if large else 20,accent)

func loadout():
	if selected_slot==1:
		label("Снежки и гранаты",42,135,30,WHITE,true)
		action("loadout","К снаряжению",494,103,204,41)
		snow_cards(false)
		return
	label("Снаряжение",42,134,30,WHITE,true)
	var equipped=C.equipped(profile.kit()[0])
	u.draw_colored_polygon(PackedVector2Array([Vector2(103,206),Vector2(1049,206),Vector2(1124,299),Vector2(28,299)]),Color("1b1b1bef"))
	u.panel(32,298,1088,2,EDGE)
	for number in range(1,6):
		var x=146+(number-1)*215
		var focus=hit("slot/"+str(number),x-106,145,212,152)
		var selected=number==selected_slot
		var accent=SUN if selected else (WHITE if focus else ICE)
		var id=C.at_slot(equipped,number)
		slot_icon(number,id,profile.kinds.front() if profile.kinds else 0,x,202,selected,focus,true)
		var title="Настроить круг" if number==1 else ("Выбрать" if id==-1 else C.items[id].title)
		plate(x-96,262,31,26,accent,4)
		mid(str(number),x-81,281,16,NAVY,true)
		label(C.SLOT_LABEL[number].to_upper(),x-56,271,13,accent,true)
		label(title,x-56,291,15,WHITE,true)
	if selected_slot==4:
		var blade=C.items[C.ICICLE]
		label("Холодное оружие",43,349,23,WHITE,true)
		box(42,375,1064,209)
		art(blade.model,204,479,275,177,true)
		label(blade.title,390,438,27,WHITE,true)
		var values=["%d ОЗ"%blade.power,"%.1f м"%C.MELEE_RANGE,"%.2f с"%blade.delay]
		for i in 3:
			var x=390+i*215
			if i:u.panel(x-24,458,1,51,EDGE)
			label(["УРОН","ДАЛЬНОСТЬ","ИНТЕРВАЛ"][i],x,472,13,DIM,true)
			label(values[i],x,502,22,ICE,true)
		label("Всегда с собой. Удерживай кнопку атаки для серии ударов.",390,552,17,DIM)
		return
	var gadget=selected_slot==5
	var current=C.at_slot(equipped,selected_slot)
	label("Гаджет" if gadget else C.SLOT_LABEL[selected_slot]+" оружие",43,349,23,WHITE,true)
	if current!=-1:action("remove","Снять",750,315,120,40)
	action("gadgets" if gadget else "gear","О гаджете" if gadget else "Магазин оружия",883,315,223,40)
	var choices=C.GADGETS if gadget else profile.PRICE.keys().filter(func(id):return C.slot_for(id)==selected_slot and id in profile.weapons)
	if choices.is_empty():
		box(42,378,1064,172)
		mid("Пока нет оружия этого класса",574,448,21,WHITE,true)
		mid("Выбери снегомёт во вкладке «Оружие»",574,483,17,DIM)
	for i in choices.size():
		var id=choices[i]
		var it=C.items[id]
		var meta="Экипирован" if current==id else (C.LIMIT[id] if gadget else TYPE[id])
		var cols=4 if gadget else 3
		var cell=268 if gadget else 358
		item_card("pick/"+str(id),it.title,meta,42+cell*(i%cols),375+127*floori(float(i)/cols),cell-11,116,icon_model(id),current==id,current==id,ICE)

func gadgets():
	label("Гаджеты",42,132,30,WHITE,true)
	var it=C.items[device]
	var descriptions={
		C.GUIDED:["Наведение", "Берёт даже снежок с камнем.", "Теряет скорость в поворотах. Ближе 7 м", "может уйти в землю. Цель может сбить", "наведение клавишей из предупреждения."],
		C.ROCKET:["Реактивный снежок", "Прямое попадание устраняет врага.", "Выстрел под ноги подбросит тебя вверх.", "Реактивные снежки идут в комплекте."],
		C.TURRET:["Автоматическая оборона","Брось капсулу на ровное место.", "До 25 м, 100 ОЗ, время работы 15 с.", "Одна на игрока, три на команду."],
		C.FORT:["Укрытие и лечение","Брось капсулу на свободную площадку.", "Вход будет с твоей стороны. Внутри", "союзники восстанавливают 10 ОЗ/с.", "Крепость держится 15 секунд."]}
	var lines=descriptions[device]
	for i in C.GADGETS.size():
		var id=C.GADGETS[i]
		var item=C.items[id]
		item_card("device/"+str(id),item.title,C.LIMIT[id],42+268*i,149,257,115,icon_model(id),id==device,profile.gadget==id,ICE)
	box(42,280,492,308)
	art(icon_model(device),288,430,440,247,true)
	box(547,280,558,308)
	label(lines[0].to_upper(),576,317,15,ICE,true)
	label(it.title,576,356,28,WHITE,true)
	for i in range(1,lines.size()):label(lines[i],576,371+i*25,17)
	action("use_gadget","Снять" if profile.gadget==device else "Экипировать",578,510,495,50,true)

func gear():
	label("Оружие",42,135,31,WHITE,true)
	action("loadout","К снаряжению",494,103,204,41)
	for index in profile.PRICE.size():
		var i=profile.PRICE.keys()[index]
		var equipped=i in profile.guns
		var text="Слот %d"%(C.slot_for(i)) if equipped else ("Куплено" if i in profile.weapons else "%d °F"%profile.PRICE[i])
		item_card("gun/"+str(i),C.items[i].title,text,42+(index%3)*223,170+floori(index/3.)*146,210,134,C.items[i].model,gun==i,equipped,ICE if i in profile.weapons else SUN)
	box(488,462,210,134)
	label("В МАТЧЕ",505,490,15,DIM,true)
	u.right("%d из 2"%profile.guns.size(),681,490,15,ICE,u.heavy)
	for j in 2:
		var x=501
		var y=504+j*41
		var title="Пусто"
		var id=C.at_slot(profile.guns,j+2)
		if id!=-1:
			title=C.items[id].title
			if hit("gun/"+str(id),x,y-6,183,37):plate(x,y-6,183,37,EDGE)
		label("0"+str(j+2),x+5,y+18,16,ICE,true)
		label(title,x+40,y+18,16)
	var it=C.items[gun]
	box(722,108,388,490)
	label(C.SLOT_LABEL[C.slot_for(gun)].to_upper(),750,146,15,ICE,true)
	label(it.title,750,186,32,WHITE,true)
	if gun==C.SNIPER:u.key_hint("СКМ","2× / 4× / 6×",928,144)
	else:u.right("Коллиматор 1×",1080,144,14,DIM)
	art(it.model,916,259,283,136)
	var power_text=str(it.power)
	if it.close_power>it.power:power_text+="–"+str(it.close_power)
	stat(752,376,"Урон",power_text+(" × "+str(it.count) if it.count>1 else ""),it.power_at(0.)*it.count/50.)
	stat(752,416,"Скорострельность","%.1f в с"%(1./it.delay),.08/it.delay)
	stat(752,456,"Скорость","%d м/с"%it.speed,it.speed/650.)
	stat(752,496,"Магазин",str(it.capacity),it.capacity/55.)
	if gun in profile.weapons:
		action("use_gun","Снять" if gun in profile.guns else "Экипировать",748,528,336,47,true)
	else:
		action("use_gun","Купить",748,528,336,47,true,"%d °F"%profile.PRICE[gun])
	label(TYPE[gun],752,344,15,ICE)
	u.right("Слот %d"%C.slot_for(gun),1078,344,15,DIM)
# Two items split along a diagonal. Larger wheels start at twelve o'clock.
static func wheel_start(count):
	return -PI*.25 if count==2 else -PI*.5

static func wheel_pick(kinds,delta):
	if delta.length_squared()<=16*16:return -1
	var count=1+kinds.size()
	var index=posmod(roundi((delta.angle()-wheel_start(count))*count/TAU),count)
	return 0 if index==0 else kinds[index-1]

func wheel(center,radius,kinds,focus,player=null):
	var slots=[0]+kinds
	var step=TAU/slots.size()
	var previewing=player==null
	for i in slots.size():
		var k=slots[i]
		var angle=wheel_start(slots.size())+step*i
		var selected=k==focus
		var empty=!previewing and !player.has_snow(k)
		var outer=radius+(4. if selected else 0.)
		var inner=radius*.48
		var gap=0. if slots.size()==1 else .018
		var a=angle-step*.5+gap
		var b=angle+step*.5-gap
		var points=ceili(120./slots.size())+1
		var fill=Color("606060") if previewing else Color("4e4e4e88")
		if selected:fill=Color("4e4e4ed9") if !previewing else Color("4e4e4e")
		elif empty:fill=Color("27272788")
		u.draw_arc(center,(inner+outer)*.5,a,b,points,fill,outer-inner,true)
		var border=C.color(k) if selected else Color("ffffff77")
		u.draw_arc(center,outer-2,a,b,points,border,4 if selected else 2,true)
		u.draw_arc(center,inner+1,a,b,points,Color("ffffff55"),2,true)
		var pos=center+Vector2.from_angle(angle)*radius*.735
		if previewing:
			var over=hit("snow/"+str(k),pos.x-22,pos.y-22,44,44)
			if over:u.draw_circle(pos,22,WHITE,false,2,true)
			art("orb"+str(k),pos.x,pos.y,37,37)
		else:
			art("orb"+str(k),pos.x,pos.y-9,48,48)
			if empty:u.draw_circle(pos-Vector2(0,9),24,Color("232323aa"))
			plate(pos.x-21,pos.y+17,42,22,NAVY,5)
			mid("∞" if k==0 else str(player.bag[k]),pos.x,pos.y+34,17,WHITE if !empty else DIM,true)

func wheel_editor():
	box(440,165,258,429)
	mid("КРУГ ВЫБОРА",569,198,16,ICE,true)
	wheel(Vector2(569,334),112,profile.kinds,kind)
	mid("%d из %d"%[1+profile.kinds.size(),C.WHEEL_SIZE],569,341,19,WHITE,true)
	if kind in profile.kinds and profile.kinds.size()>1:
		mid("Позиция %d"%(profile.kinds.find(kind)+2),569,492,16,DIM)
		action("earlier","Назад",455,518,108,43)
		action("later","Вперёд",575,518,108,43)
	else:
		mid("Выбери снежок слева,",569,507,15,DIM)
		mid("чтобы изменить круг",569,532,15,DIM)

func snow_cards(crafting):
	for index in 1+profile.SPECIAL.size():
		var k=0 if index==0 else profile.SPECIAL[index-1]
		var active=k==0 or k in profile.kinds
		var meta="В круге" if active else ("Доступен" if k in profile.crafted else "Нужен крафт")
		if crafting:
			meta="Открыт"
			if k!=0 and k not in profile.crafted:
				var cost=profile.COST[k]
				meta=str(cost)+(" льдинки" if cost in [2,3,4] else " льдинок") if k in profile.recipes else "Нужен рецепт"
		var w=322 if crafting else 388
		var h=58 if crafting else 39
		var x=42+(index%2)*334 if crafting else 42
		var y=165+floori(index/2.)*65 if crafting else 165+index*43
		var focus=hit("snow/"+str(k),x,y,w,h)
		var accent=C.color(k)
		plate(x,y,w,h,accent if k==kind else (WHITE if focus else EDGE),5)
		plate(x+2,y+2,w-4,h-4,Color("4f4f4f") if k==kind else TILE,5)
		art("orb"+str(k),x+27,y+h*.5,42 if crafting else 32,h-6)
		label(C.names[k],x+58,y+(24 if crafting else 25),15,WHITE,true)
		if crafting:label(meta,x+58,y+45,14,GREEN if active else accent)
		else:u.right(meta,x+w-14,y+25,14,GREEN if active else DIM)
		if active and crafting:mid("✓",x+w-21,y+35,16,GREEN,true)
	if crafting:
		box(42,496,656,102)
		art("front/chest",108,546,96,79)
		label("Кейсы за матчи",171,539,17,WHITE,true)
		plate(336,518,86,28,TILE,5)
		mid(profile.cases,379,538,16,SUN,true)
		label("Снегомёты, рецепты, °F и льдинки",171,567,15,ICE)
		if profile.cases>0:action("open_case","Открыть",488,523,184,44,true)
		else:label("За 1 матч",553,553,16,DIM)
	else:
		wheel_editor()
	box(722,108,388,490)
	label(INFO[kind].to_upper(),747,144,15,C.color(kind),true)
	label(C.names[kind],747,183,24 if C.names[kind].length()>18 else 30,WHITE,true)
	art("orb"+str(kind),914,272,151,151)
	u.draw_multiline_string(u.font,Vector2(748,378),DESC[kind],HORIZONTAL_ALIGNMENT_LEFT,333,17,3,DIM)
	var known=kind==0 or kind in profile.crafted
	label("Запас на матч",748,457,16,DIM)
	u.right("∞" if kind==0 else str(profile.SUPPLY[kind]),1080,458,22,C.color(kind),u.heavy)
	if kind==0:
		mid("Всегда в круге",915,551,18,ICE,true)
	elif known:
		label("Открыт навсегда",748,493,16,GREEN)
		if crafting:action("kinds","К снаряжению",748,528,336,47,true)
		elif kind not in profile.kinds and profile.kinds.size()>=C.WHEEL_SIZE-1:
			mid("Круг заполнен. Убери один предмет",915,556,16,SUN,true)
		else:action("use_snow","Убрать из круга" if kind in profile.kinds else "Добавить в круг",748,528,336,47,true)
	elif !crafting:
		action("craft","К рецепту",748,528,336,47,true)
	elif kind not in profile.recipes:
		var unlock="Рецепт выпадает из кейса"
		for job in profile.JOBS:
			if job[4]==kind:unlock="Кейс или "+job[0].to_lower()
		label(unlock,748,496,16,SUN)
		action("jobs","К заданиям",748,528,336,47)
	else:
		label("Рецепт получен",748,495,16,GREEN)
		crystal(1019,489,10)
		u.right("%d из %d"%[profile.ice,profile.COST[kind]],1080,496,16,ICE)
		action("craft_now","Создать",748,528,336,47,true)
	label("Запас пополняется в начале матча",42,628,15,DIM)
	u.key_hint(u.g.prefs.key(8),"Удерживай для выбора в бою",748,628)
func draw():
	if reel.active:
		reel.draw(self)
		return
	var now=Time.get_ticks_msec()
	if now>=next_refresh:
		next_refresh=now+1000
		profile.refresh()
	if u.screen=="home":home()
	else:
		u.panel(0,0,1152,648,Color("161616"))
		for i in 16:u.line(Vector2(i*100-300,648),Vector2(i*100+100,78),Color("4e4e4e0c"),2)
		match u.screen:
			"gear":gear()
			"loadout":loadout()
			"gadgets":gadgets()
			"jobs":jobs()
			"craft":
				label("Снежки и гранаты",42,135,31,WHITE,true)
				snow_cards(true)
	header()
	u.idx=clampi(u.idx,0,u.rows.size()-1)
	if now<until or profile.save_error:
		var text="Не удалось сохранить профиль" if profile.save_error else note
		var width=u.font.get_string_size(text,HORIZONTAL_ALIGNMENT_LEFT,-1,17).x+50
		plate(576-width*.5,82,width,37,NAVY)
		mid(text,576,107,17,SUN)
func flash(text):
	note=text
	until=Time.get_ticks_msec()+2300
func handle(key):
	if u.screen not in PAGES:return false
	if u.g.accounts and u.g.accounts.equipment(self,key):return true
	if reel.active:
		reel.handle(self,key)
		return true
	if key in PAGES:
		until=0
		if key=="loadout" and selected_slot==1:selected_slot=2
		if key=="gadgets" and profile.gadget!=-1:device=profile.gadget
		u.show_page(key)
	elif key.begins_with("gun/"):gun=int(key.substr(4))
	elif key.begins_with("snow/"):kind=int(key.substr(5))
	elif key=="kinds" or key.begins_with("slot/"):
		selected_slot=1 if key=="kinds" else int(key.substr(5))
		u.show_page("loadout")
	elif key.begins_with("device/"):device=int(key.substr(7))
	elif key=="use_gadget":profile.toggle_gadget(device)
	elif key=="remove":
		if selected_slot==5:profile.toggle_gadget(profile.gadget)
		else:profile.toggle_weapon(C.at_slot(profile.guns,selected_slot))
	elif key.begins_with("pick/"):
		var id=int(key.substr(5))
		if id in C.GADGETS:
			device=id
			if profile.gadget!=id:profile.toggle_gadget(id)
		elif id not in profile.guns:profile.toggle_weapon(id)
	elif key=="use_gun":
		if gun in profile.weapons:profile.toggle_weapon(gun)
		elif profile.buy(gun):flash("Оружие «%s» куплено навсегда"%C.items[gun].title)
		else:flash("Не хватает %d °F"%[profile.PRICE[gun]-profile.fahrenheit])
	elif key=="use_snow":profile.toggle_snow(kind)
	elif key in ["earlier","later"]:profile.move_snow(kind,-1 if key=="earlier" else 1)
	elif key=="open_case":
		reel.begin(self)
	elif key=="craft_now":
		if profile.craft(kind):flash("Открыто навсегда — «%s»"%C.names[kind])
		else:flash("Нужны льдинки из кейсов или за задания")
	else:return false
	return true
