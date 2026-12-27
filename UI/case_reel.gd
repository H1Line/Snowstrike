extends RefCounted

const C=preload("res://Inventory/catalog.gd")
const STEP=202.
const WIN=32
const DURATION=4.65
const TINT={"weapon":Color("ffb64b"),"recipe":Color("c397ff"),"fahrenheit":Color("69efbf"),"ice":Color("64d5ff")}
const NAMES={"weapon":"Снегомёт","recipe":"Рецепт","fahrenheit":"Фаренгейты","ice":"Льдинки"}
var active=false
var elapsed=0.
var odds=[]
var strip=[]
var rng=RandomNumberGenerator.new()
var offset=0.
var index=0

func begin(menu):
	if active or menu.profile.cases<=0:return
	if menu.u.g.accounts:
		menu.u.g.accounts.run("case")
		return
	var pool=menu.profile.case_pool()
	var prize=menu.profile.open_case()
	spin(menu,pool,prize)

func spin(menu,pool,prize):
	if prize.is_empty():return
	strip.clear()
	for j in WIN+5:strip.append(prize if j==WIN else menu.profile.draw_prize(pool,rng))
	odds=pool.odds
	offset=rng.randf_range(-.29,.29)
	elapsed=0.
	active=true
	menu.u.idx=0
	menu.u.rows.clear()
	menu.u.zones.clear()
	index=roundi(position())

func position():
	var t=clampf(elapsed/DURATION,0.,1.)
	return lerpf(3.,WIN+offset,1.-pow(1.-t,2.65))-offset*smoothstep(DURATION,DURATION+.24,elapsed)

func reveal(menu):
	elapsed=DURATION
	menu.u.idx=0
	menu.u.rows.clear()
	menu.u.zones.clear()
	menu.u.g.audio.fx("rare" if strip[WIN][0] in ["weapon","recipe"] else "unseal")

func advance(menu,dt):
	var spinning=elapsed<DURATION
	elapsed+=dt
	if !spinning:return
	if elapsed>=DURATION:
		reveal(menu)
		return
	var current=roundi(position())
	if index!=current:
		index=current
		menu.u.g.audio.fx("detent",null,-3.)

func handle(menu,key):
	if elapsed<DURATION:
		if key in ["skip","close"]:reveal(menu)
		return
	if key not in ["again_case","close"]:return
	active=false
	menu.u.idx=0
	menu.u.rows.clear()
	menu.u.zones.clear()
	if key=="again_case":begin(menu)

func card(menu,prize,x,y,scale_factor,fade):
	var ui=menu.u
	var kind=prize[0]
	var value=prize[1]
	var tint=TINT[kind]
	ui.draw_set_transform(Vector2(x,y),0.,Vector2.ONE*scale_factor)
	menu.plate(-95,-107,190,214,menu.EDGE.lerp(tint,.48),12)
	menu.plate(-93,-105,186,210,Color("1f1f1f").lerp(tint,.09),11)
	for j in 9:
		ui.draw_circle(Vector2(0,-15),80-j*7,Color(tint,.022))
	for i in 6:
		var a=Vector2(-87+i*21,39)
		ui.line(a,a+Vector2(70,-114),Color(tint,.085),2)
	menu.plate(-93,45,186,60,Color("181818ee"),9)
	menu.mid(NAMES[kind].to_upper(),0,-80,12,tint,true)
	var title=""
	match kind:
		"weapon":
			menu.art(C.items[value].model,0,-13,174,90)
			title=C.items[value].title
		"recipe":
			ui.draw_arc(Vector2(0,-14),46,0,TAU,48,Color(tint,.5),1.5,true)
			for j in 4:
				var d=Vector2.RIGHT.rotated(j*PI*.5)
				ui.line(Vector2(0,-14)+d*40,Vector2(0,-14)+d*51,tint,2)
			menu.art("orb"+str(value),0,-14,69,69)
			title=C.short_names[value]
		"fahrenheit":
			for j in 3:
				ui.draw_circle(Vector2(0,-10-j*3),42,[Color("104741"),tint,Color("136051")][j],true,-1,true)
			ui.draw_arc(Vector2(0,-16),36,0,TAU,48,tint,1.8,true)
			menu.mid("°F",0,-3,34,menu.WHITE,true)
			title="+%d °F"%value
		"ice":
			menu.crystal(-33,-9,24)
			menu.crystal(35,-7,22)
			menu.crystal(0,-21,43)
			title="+%d"%value
	menu.mid(title,0,84,20,menu.WHITE,true)
	if fade>0.:menu.plate(-95,-107,190,214,Color("0e0e0e",fade),12)
	ui.draw_set_transform(Vector2.ZERO,0.,Vector2.ONE)

func draw(menu):
	var ui=menu.u
	var done=elapsed>=DURATION
	var t=maxf(0.,elapsed-DURATION)
	var lift=smoothstep(.02,.38,t)
	var accent=TINT[strip[WIN][0]] if done else menu.SUN
	var at=position()
	ui.panel(0,0,1152,648,Color("121212"))
	for j in 22:
		ui.draw_circle(Vector2(576,295),670-j*28,Color(accent,.010 if done else .005))
	for j in 100:
		var p=Vector2(fposmod(j*273.7+elapsed*(8+j%9),1152.),fposmod(j*j*32.1+elapsed*(12+j%19),648.))
		ui.draw_circle(p,1.+(j%3)*.35,Color(menu.ICE,.13+(j%4)*.06))
	menu.art("front/chest",62,51,61,55)
	menu.label("ЗИМНИЙ КЕЙС",106,58,18,menu.WHITE,true)
	ui.right("В запасе",1020,58,16,menu.DIM)
	menu.plate(1034,32,72,36,menu.TILE)
	menu.mid(menu.profile.cases,1070,57,18,menu.SUN,true)
	ui.panel(42,91,1068,1,menu.EDGE)
	menu.mid("Ваша награда" if done else "Открытие кейса",576,146,32,menu.WHITE,true)
	ui.panel(0,180,1152,250,Color("0f0f0fba"))
	for y in [178,430]:
		ui.panel(0,y,1152,2,menu.EDGE)
		for j in 61:
			var h=9 if j%5==0 else 4
			ui.panel(575+(j-30)*19,y-h if y<300 else y+2,2,h,menu.EDGE)
	for j in range(maxi(0,floori(at)-3),mini(strip.size(),ceili(at)+4)):
		if done and j==WIN:continue
		var diff=j-at
		card(menu,strip[j],576+STEP*diff,305,1.,minf(.85,absf(diff)*.13+lift*.43))
	if done:
		for j in 42:
			var d=Vector2.RIGHT.rotated(j*2.4)
			var dist=125+(1.-pow(1.-minf(1.,t),3.))*(50+j%7*23)
			var point=Vector2(576,305)+d*dist+Vector2.DOWN*60*t*t
			if t<1.:ui.line(point,point+d*(5+j%11),Color(accent,1.-t),2)
		card(menu,strip[WIN],576+STEP*(WIN-at),305,1.+lift*.19+.05*sin(PI*minf(1.,t/.38)),0.)
	else:
		ui.panel(574,184,4,243,Color("ffbf4470"))
		ui.panel(575,184,2,243,menu.SUN)
	for sign_y in [-1,1]:
		var tip=Vector2(576,305+sign_y*(103+lift*21))
		ui.draw_colored_polygon([tip,tip+Vector2(-13,sign_y*24),tip+Vector2(13,sign_y*24)],accent)
	if done:
		var desc={"weapon":"Открыто в снаряжении","recipe":"Доступно для создания во вкладке «Снежки»","ice":"Льдинки добавлены в профиль","fahrenheit":"Фаренгейты добавлены в профиль"}
		menu.mid(desc[strip[WIN][0]],576,491,18,accent,true)
		var another=menu.profile.cases>0
		menu.action("close","Готово",334 if another else 456,541,236,52,!another)
		if another:menu.action("again_case","Открыть ещё",582,541,236,52,true)
	else:
		for j in NAMES.size():
			var id=NAMES.keys()[j]
			var x=249+218*j
			menu.mid(NAMES[id],x,481,15,menu.DIM)
			menu.mid("%d%%"%odds[j],x,510,22,TINT[id] if odds[j] else menu.DIM,true)
		menu.action("skip","Пропустить",458,541,236,52)
