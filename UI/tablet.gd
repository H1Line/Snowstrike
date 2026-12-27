extends RefCounted

const DISPLAY=Rect2(96,74,960,500)
const CATALOG=Rect2(116,166,584,388)
const DETAIL=Rect2(733,134,310,259)
const BUY=Rect2(744,476,288,66)
const CLOSE=Rect2(1006,74,50,43)
const MINT=Color("adf9d1")
const PALE=Color("eafff6")
const MUTED=Color("9fbcb4")
const DARK=Color("1f1f1f")
var overlay
var scroll
var previews=[]
var angles=[.56,-.68]
const LESS=Rect2(744,418,45,40)
const MORE=Rect2(843,418,45,40)
const TITLES=["САЛЮТ","ЛЕЧЕНИЕ"]
var selected=0
var count=1
var drag=-1
var opened=0
var slide=0.
var frame=StyleBoxFlat.new()

func open(u):
	opened=Time.get_ticks_msec()
	drag=-1
	slide=640.
	if !overlay:
		setup(u)
	scroll.show()
	overlay.show()
	scroll.position=CATALOG.position+Vector2.DOWN*slide
	overlay.position=DISPLAY.position+Vector2.DOWN*slide

func hide():
	if overlay:
		overlay.hide()
		scroll.hide()

func setup(u):
	for j in 2:
		var viewport=u.front.preview_viewport("salvo"+str(j),true)
		viewport.size=Vector2i(528,640)
		viewport.render_target_update_mode=SubViewport.UPDATE_WHEN_VISIBLE
		var model
		if j==0:model=u.g.arena.level.supply.art.model(viewport,"launcher")
		else:model=preload("res://Assets/kit.gd").model("orb2",viewport,Vector3.UP*1.03,0.,9.)
		previews.append(model)
		var camera=Camera3D.new()
		viewport.add_child(camera)
		camera.projection=Camera3D.PROJECTION_ORTHOGONAL
		camera.size=3.12
		camera.position=Vector3(0,3.35,5)
		camera.look_at(Vector3.UP*1.03)
		var light=DirectionalLight3D.new()
		viewport.add_child(light)
		light.rotation_degrees=Vector3(-48,-35,0)
		light.light_energy=1.15
		light.shadow_enabled=true
	scroll=ScrollContainer.new()
	scroll.size=CATALOG.size
	scroll.horizontal_scroll_mode=ScrollContainer.SCROLL_MODE_SHOW_NEVER
	scroll.vertical_scroll_mode=ScrollContainer.SCROLL_MODE_DISABLED
	u.add_child(scroll)
	var row=HBoxContainer.new()
	scroll.add_child(row)
	row.add_theme_constant_override("separation",16)
	for j in TITLES.size():
		var card=Control.new()
		card.custom_minimum_size=Vector2(284,388)
		card.draw.connect(draw_card.bind(card,u,j))
		row.add_child(card)
	overlay=ColorRect.new()
	overlay.mouse_filter=Control.MOUSE_FILTER_IGNORE
	overlay.size=DISPLAY.size
	overlay.material=ShaderMaterial.new()
	overlay.material.shader=preload("res://UI/tablet.gdshader")
	u.add_child(overlay)

func update():
	var t=clampf((Time.get_ticks_msec()-opened)/320.,0.,1.)
	slide=roundf(632*pow(1.-t,4)-8.*sin(t*PI)*t)
	scroll.position=CATALOG.position+Vector2.DOWN*slide
	overlay.position=DISPLAY.position+Vector2.DOWN*slide
	for j in 2:
		previews[j].rotation.y=angles[j]+.13*sin(Time.get_ticks_msec()*.00085+j)

func status(u,s,p):
	if s.flights(p.uid).size()>=s.DRONES:return "ДРОНЫ ЗАНЯТЫ"
	if selected==1:
		if s.heal_limit(p)==0:return "ЛИМИТ ЛЕЧЕНИЯ"
		if s.balance(p.uid)<count*s.HEAL_PRICE:return "НЕДОСТУПНО"
	else:
		var order=s.orders.get(p.uid)
		if order:return ["В ПУТИ","ДОСТАВЛЕНО","В ИНВЕНТАРЕ","УСТАНОВЛЕНО","ЛИМИТ ИСЧЕРПАН"][order.state]
		if s.active(p.team)>=2:return "ЛИМИТ КОМАНДЫ"
		if s.balance(p.uid)<s.PRICE:return "НЕДОСТУПНО"
	return "НЕДОСТУПНО" if u.g.rules.prep>0 else ""

func input(u,e,s,p):
	if e is InputEventMouseMotion and drag>=0:
		angles[drag]+=e.relative.x*.015
		return
	if !(e is InputEventMouseButton):return
	if !e.pressed:
		if e.button_index==MOUSE_BUTTON_LEFT:drag=-1
		return
	var point=e.position-Vector2.DOWN*slide
	var slot=0 if CATALOG.has_point(point) else (1 if DETAIL.has_point(point) else -1)
	if e.button_index==MOUSE_BUTTON_LEFT:
		if CLOSE.has_point(point):u.show_page("play")
		elif selected and (LESS.has_point(point) or MORE.has_point(point)):
			count=clampi(count+(1 if MORE.has_point(point) else -1),1,maxi(1,s.heal_limit(p)))
		elif BUY.has_point(point) and status(u,s,p)=="":
			u.delivery.send(u,s.BUY_HEAL if selected else s.BUY,Vector2(count,0) if selected else Vector2.ZERO)
			u.show_page("play")
		elif slot>=0:
			if slot==0:
				var pos=point.x-CATALOG.position.x+scroll.scroll_horizontal
				if fmod(pos,300.)>=284.:return
				selected=int(pos/300.)
				for card in scroll.get_child(0).get_children():card.queue_redraw()
			drag=selected
	elif slot>=0 and e.button_index in [MOUSE_BUTTON_WHEEL_UP,MOUSE_BUTTON_WHEEL_DOWN]:
		var step=1 if e.button_index==MOUSE_BUTTON_WHEEL_DOWN else -1
		if slot==0 and scroll.get_h_scroll_bar().max_value>scroll.size.x:
			scroll.scroll_horizontal+=step*120
		else:angles[selected if slot==1 else int((point.x-CATALOG.position.x)/300.)]+=step*.29

func draw_card(card,u,j):
	var size=card.custom_minimum_size
	var active=selected==j
	card.draw_rect(Rect2(Vector2.ZERO,size),Color("373737") if active else Color("2d2d2d"))
	for k in 11:
		var x=k*30
		if x<size.x:card.draw_line(Vector2(x,0),Vector2(x,302),Color("99e3c113"))
		card.draw_line(Vector2(0,x),Vector2(size.x,x),Color("99e3c113"))
	card.draw_set_transform(Vector2(142,263),0,Vector2(1,.24))
	for k in 2:card.draw_circle(Vector2.ZERO,96-k*16,Color("9ff9cf55"),false,2,true)
	card.draw_set_transform(Vector2.ZERO)
	card.draw_texture_rect(u.front.previews["salvo"+str(j)],Rect2(40,38,204,248),false)
	var w=106 if !j else 140
	card.draw_colored_polygon([Vector2(20,18),Vector2(w+14,18),Vector2(w+8,46),Vector2(14,46)],MINT if active else MUTED)
	card.draw_string(u.heavy,Vector2(28,38),"ГАДЖЕТ" if !j else "РАСХОДНИК",HORIZONTAL_ALIGNMENT_LEFT,-1,15,DARK)
	card.draw_rect(Rect2(0,302,size.x,86),Color("2c2c2c") if active else Color("282828"))
	card.draw_string(u.heavy,Vector2(19,337),TITLES[j],HORIZONTAL_ALIGNMENT_LEFT,-1,21,PALE)
	u.delivery.gem(card,Vector2(31,362))
	var s=u.g.arena.level.supply
	card.draw_string(u.heavy,Vector2(51,368),str(s.HEAL_PRICE if j else s.PRICE),HORIZONTAL_ALIGNMENT_LEFT,-1,18,MINT)
	if active:card.draw_rect(Rect2(1,1,size.x-2,size.y-2),MINT,false,2)

func shell(u,rect,color,radius):
	frame.bg_color=color
	frame.set_corner_radius_all(radius)
	u.draw_style_box(frame,rect)

func draw(u,s,p):
	u.draw_set_transform(Vector2.DOWN*slide)
	shell(u,Rect2(61,56,1030,560),Color("101010ac"),38)
	shell(u,Rect2(61,40,1030,562),Color("aeaeae"),38)
	shell(u,Rect2(64,43,1024,556),Color("434343"),35)
	shell(u,Rect2(70,49,1012,544),Color("747474"),29)
	shell(u,Rect2(88,66,976,516),Color("202020"),13)
	for x in [79,1073]:
		for y in [66,576]:
			u.draw_circle(Vector2(x,y),5,Color("242424"))
			u.line(Vector2(x-2,y+2),Vector2(x+2,y-2),Color("a8a8a8"),1)
		for y in range(273,374,8):u.draw_circle(Vector2(x,y),2,Color("242424"))
	u.draw_circle(Vector2(576,57),6,Color("141414"))
	u.draw_circle(Vector2(576,57),3,Color("355768"))
	u.panel(96,74,960,500,Color("212121"))
	u.panel(720,116,336,458,Color("2e2e2e"))
	u.panel(96,74,960,42,Color("171717"))
	u.txt("%02d:%02d"%[int(u.g.rules.time)/60,int(u.g.rules.time)%60],119,101,16,PALE,u.heavy)
	for j in 4:u.panel(187+j*5,101-j*3,3,3+j*3,MUTED)
	u.draw_rect(Rect2(218,90,25,12),MUTED,false,1)
	u.panel(221,93,17,6,MUTED)
	u.panel(244,93,2,6,MUTED)
	var busy=s.flights(p.uid)
	busy.sort_custom(func(a,b):return a.time<b.time)
	for j in s.DRONES:
		var x=697+j*102
		var tint=MINT if j<busy.size() else MUTED
		for side in [-1,1]:
			u.line(Vector2(x+side*5,95),Vector2(x+side*11,91),tint,2)
			u.panel(x+side*11-6,88,12,2,tint)
		u.plate(x-7,93,14,7,tint,2)
		if j<busy.size():u.txt("%d с"%maxi(0,ceili(busy[j].time-u.g.rules.time)),x+23,101,15,MINT,u.heavy)
		else:u.txt("Готов",x+23,101,14,MUTED)
	u.delivery.gem(u,Vector2(933,95))
	u.txt(s.balance(p.uid),954,102,19,MINT,u.heavy)
	for side in [-1,1]:u.line(Vector2(1023,95+side*7),Vector2(1037,95-side*7),PALE,2)
	u.txt("КАТАЛОГ",117,151,23,PALE,u.heavy)
	var dy=48 if selected else 0
	u.front.art("salvo"+str(selected),888,257-dy*.48,218-dy*.5,264-dy*.5)
	u.txt(TITLES[selected],744,416-dy,29,PALE,u.heavy)
	u.txt("Восстанавливает %d ОЗ"%p.HEAL_HP if selected else "Два залпа по пять фейерверков",744,447-dy,16,MUTED)
	if selected:
		count=mini(count,maxi(1,s.heal_limit(p)))
		for rect in [LESS,MORE]:
			var enabled=count>1 if rect==LESS else count<s.heal_limit(p)
			u.plate(rect.position.x,rect.position.y,45,40,MINT if enabled else Color("494949"),5)
			u.mid("−" if rect==LESS else "+",rect.get_center().x,446,24,DARK,u.heavy)
		u.mid(count,816,445,20,PALE,u.heavy)
		u.delivery.gem(u,Vector2(968,438))
		u.txt(count*s.HEAL_PRICE,987,445,20,MINT,u.heavy)
	var title=status(u,s,p)
	var can_buy=title==""
	if can_buy:title="ЗАКАЗАТЬ"
	var hot=BUY.has_point(u.get_local_mouse_position()-Vector2.DOWN*slide)
	u.plate(744,476,288,66,(PALE if hot else MINT) if can_buy else Color("494949"),10)
	u.mid(title,888,516,19,DARK if can_buy else MUTED,u.heavy)
	u.draw_set_transform(Vector2.ZERO)
