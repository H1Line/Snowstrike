extends RefCounted

var items=[]
var storm_state=""
var deaths=0

func clear():
	items.clear()
	storm_state=""
	deaths=0

func post(text,color,major=false,seconds=3.):
	var count=1
	for item in items:
		if item.text==text and item.major==major:
			count=item.count+1
			items.erase(item)
			break
	items.push_front({"text":text,"color":color,"major":major,"count":count,"age":0.,"duration":seconds,"y":0.})
	var limit=2 if major else 4
	for item in items:
		if item.major==major:
			limit-=1
			if limit<0:
				items.erase(item)
				break

func tick(dt):
	var rows=[0,0]
	for index in range(items.size()-1,-1,-1):
		var item=items[index]
		item.age+=dt
		if item.age>=item.duration:items.remove_at(index)
	for item in items:
		var lane=int(item.major)
		item.y=lerpf(item.y,rows[lane]*(53. if item.major else 33.),1.-exp(-dt*19.))
		rows[lane]+=1

func banner(u,text,color,seconds=-1,y=225,age=1.,left=1.):
	var enter=1.-pow(1.-minf(1.,age/.32),3)
	var exit=1.-smoothstep(0.,.48,left)
	var alpha=enter*(1.-exit)
	if alpha<=0.:return
	var label=text+("    %d с"%seconds if seconds>=0 else "")
	var half=576.*enter*(1.-smoothstep(.16,.88,exit))
	var fill=Color(u.ink,.89*alpha)
	var edge=Color(u.ink,.24*alpha)
	for side in [-1,1]:
		var a=Vector2(576,y+24.*exit)
		var b=a+Vector2(half*side,0)
		var down=Vector2(0,49.*(1.-exit))
		if half>1.:u.draw_polygon([a,b,b+down,a+down],[fill,edge,edge,fill])
		if !u.g.settings.fx:continue
		if age<.35:
			var front=Vector2(side*half,0)
			var trail=front*.6
			var clear=Color(color,0.)
			var flash=Color(u.snow,1.-age/.35)
			u.draw_polygon([a+trail,a+front,a+front+down,a+trail+down],[clear,flash,flash,clear])
		if exit>0.:
			for i in 23:
				var pos=Vector2(576+side*(i*10.+(65.+i%5*37.)*exit),y+23+sin(i*18.)*(11.+exit*47.)-13.*exit)
				var size=(2.+i%4)*(1.-exit)
				u.draw_rect(Rect2(pos,Vector2.ONE*size),Color(color if i%3==0 else u.snow,sin(PI*exit)))
	var zoom=1.-.35*exp(-age*13.)*cos(age*19.)
	u.draw_set_transform(Vector2(576,y+25-12.*exit),0,Vector2(1.+exit*.18,1.-exit)*zoom)
	u.draw_string(u.heavy,Vector2(-540,9),label,HORIZONTAL_ALIGNMENT_CENTER,1080,26,Color(color.lerp(u.snow,.32),alpha))
	u.draw_set_transform(Vector2.ZERO)

func draw(u):
	for item in items:
		var alpha=smoothstep(0.,.26,item.age)*smoothstep(0.,.23,item.duration-item.age)
		var text=item.text+("  ×%d"%item.count if item.count>1 else "")
		if item.major:
			banner(u,text,item.color,-1,roundf(167-item.y),item.age,item.duration-item.age)
		else:
			var y=roundf(17+item.y)
			var w=ceilf(u.font.get_string_size(text,HORIZONTAL_ALIGNMENT_LEFT,-1,16).x)+32
			var x=1136-w+roundf((1.-alpha)*48)
			u.plate(x,y,w,30,Color(u.shade,.93*alpha))
			u.txt(text,x+16,y+21,16,Color(item.color.lerp(u.snow,.63),alpha))

func mega(u,level,local,watched):
	var state=str(level.phase)+str(level.moving)
	if state!=storm_state:
		if level.moving:post("Метель наступает    ·    Фаза %d"%level.phase,u.gold,true)
		elif level.phase>0:post("Метель остановилась",u.blue,true)
		storm_state=state
	var remaining=maxi(0,u.g.rules.RESPAWNS-local.deaths)
	if local.deaths!=deaths:
		deaths=local.deaths
		post("Вы выбыли" if deaths>u.g.rules.RESPAWNS else "Осталось возрождений    %d"%remaining,u.red,true)
	var title="Метель    %d / %d"%[level.phase,level.STARTS.size()] if level.phase else "Затишье"
	var status="Финальная зона"
	if level.countdown:
		status=("Наступает" if level.moving else ("До метели" if !level.phase else "До след. фазы"))+"    %d с"%level.countdown
	u.plate(403,56,346,31,u.shade)
	u.txt(title,417,77,15,u.blue,u.heavy)
	u.right(status,732,77,15,u.gold if level.moving else u.snow)
	for i in level.STARTS.size():
		var x=413+i*82
		u.panel(x,85,79,3,u.soft if i>=level.phase else u.blue)
		if i==level.phase-1 and level.moving:
			u.panel(x,85,79*(1.-level.countdown/level.TRAVEL),3,u.gold)
	u.plate(18,15,104,36,u.shade)
	for i in u.g.rules.RESPAWNS:
		var color=u.red if i<remaining else Color("45556f")
		var at=Vector2(41+i*29,32)
		u.draw_circle(at+Vector2(-5,-3),6,color,true,-1,true)
		u.draw_circle(at+Vector2(5,-3),6,color,true,-1,true)
		u.draw_colored_polygon([at+Vector2(-10,-.1),at+Vector2(10,-.1),at+Vector2(0,11)],color)
	if watched.hp>0 and level.outside_front(watched.position):
		var distance=ceili(maxf(absf(watched.position.x),absf(watched.position.z))-level.radius)
		banner(u,"Метель   −%d ОЗ/с    ·    До границы %d м"%[level.DAMAGE[level.phase],distance],u.red)
