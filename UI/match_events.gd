extends RefCounted

var items=[]
var storm_state=""
var deaths=0

func clear():
	items.clear()
	storm_state=""
	deaths=0

func post(text,color,major=false,seconds=1.98,victim=""):
	var count=1
	for item in items:
		if item.text==text and item.major==major and item.victim==victim:
			count=item.count+1
			items.erase(item)
			break
	items.push_front({"text":text,"victim":victim,"color":color,"major":major,"count":count,"age":0.,"duration":seconds,"y":0.})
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
	var enter=1.-pow(1.-minf(1.,age/.16),3)
	var exit=1.-smoothstep(0.,.21,left)
	var alpha=enter*(1.-exit)
	if alpha<=0.:return
	var half=576.*enter*(1.-smoothstep(.16,.88,exit))
	var fill=Color(u.ink,.89*alpha)
	var edge=Color(u.ink,.24*alpha)
	for side in [-1,1]:
		var a=Vector2(576,y+24.*exit)
		var b=a+Vector2(half*side,0)
		var down=Vector2(0,49.*(1.-exit))
		if half>1.:u.draw_polygon([a,b,b+down,a+down],[fill,edge,edge,fill])
		if !u.g.settings.fx:continue
		if age<.17:
			var front=Vector2(side*half,0)
			var trail=front*.6
			var clear=Color(color,0.)
			var flash=Color(u.snow,1.-age/.17)
			u.draw_polygon([a+trail,a+front,a+front+down,a+trail+down],[clear,flash,flash,clear])
		if exit>0.:
			for i in 23:
				var pos=Vector2(576+side*(i*10.+(65.+i%5*37.)*exit),y+23+sin(i*18.)*(11.+exit*47.)-13.*exit)
				var size=(2.+i%4)*(1.-exit)
				u.draw_rect(Rect2(pos,Vector2.ONE*size),Color(color if i%3==0 else u.snow,sin(PI*exit)))
	var zoom=1.-.35*exp(-age*23.)*cos(age*34.)
	u.draw_set_transform(Vector2(576,y+25-12.*exit),0,Vector2(1.+exit*.18,1.-exit)*zoom)
	var tint=Color(color.lerp(u.snow,.32),alpha)
	var offset=0.
	if seconds>=0:
		var timer="%d с"%seconds
		var width=u.heavy.get_string_size(timer,HORIZONTAL_ALIGNMENT_LEFT,-1,18).x+24
		var edge_x=(u.heavy.get_string_size(text,HORIZONTAL_ALIGNMENT_LEFT,-1,26).x+width+16)*.5
		offset=(width+16)*.5
		u.plate(edge_x-width,-16,width,32,tint,6)
		u.mid(timer,edge_x-width*.5,6,18,Color(u.ink,alpha),u.heavy)
	u.draw_string(u.heavy,Vector2(-540-offset,9),text,HORIZONTAL_ALIGNMENT_CENTER,1080,26,tint)
	u.draw_set_transform(Vector2.ZERO)

func draw(u):
	for item in items:
		var alpha=smoothstep(0.,.13,item.age)*smoothstep(0.,.15,item.duration-item.age)
		var text=item.text
		if item.major:
			banner(u,text,item.color,-1,roundf(167-item.y),item.age,item.duration-item.age)
		else:
			var y=roundf(17+item.y)
			var w=ceilf(u.font.get_string_size(text,HORIZONTAL_ALIGNMENT_LEFT,-1,16).x)+32
			var edge_x=1136+roundf((1.-alpha)*48)
			if item.count>1:
				u.plate(edge_x-44,y,44,30,Color(item.color,alpha),5)
				u.mid("×%d"%item.count,edge_x-22,y+20,14,Color(u.ink,alpha),u.heavy)
				edge_x-=48
			if item.victim!="":
				var width=ceilf(u.font.get_string_size(item.victim,HORIZONTAL_ALIGNMENT_LEFT,-1,16).x)+32
				u.plate(edge_x-width,y,width,30,Color(u.ink.lerp(u.red,.28),alpha))
				u.right(item.victim,edge_x-16,y+21,16,Color(u.snow,alpha))
				edge_x-=width+3
			var x=edge_x-w
			u.plate(x,y,w,30,Color(u.shade,.93*alpha))
			u.txt(text,x+16,y+21,16,Color(u.blue if item.victim!="" else item.color.lerp(u.snow,.63),alpha))

func mega(u,level,local,watched):
	var state=str(level.phase)+str(level.moving)
	if state!=storm_state:
		if level.moving:post("Надвигается метель",u.gold,true)
		elif level.phase>0:post("Метель стихла",u.blue,true)
		storm_state=state
	var remaining=maxi(0,u.g.rules.RESPAWNS-local.deaths)
	if local.deaths>deaths:
		deaths=local.deaths
		post("Вы выбыли" if deaths>u.g.rules.RESPAWNS else ["Последняя жизнь","Осталось одно возрождение","Осталось два возрождения"][remaining],u.red,true)
	var hue=u.gold if level.moving else u.blue
	u.plate(450,56,252,44,u.shade)
	var status="Метель наступает" if level.moving else "До новой фазы"
	if !level.phase:status="До метели"
	if !level.countdown:status="Финальная зона"
	u.txt(status,466,78,15,hue,u.heavy)
	if level.countdown:
		u.plate(626,60,68,24,hue,5)
		u.mid("%02d:%02d"%[level.countdown/60,level.countdown%60],660,78,15,u.ink,u.heavy)
	for i in level.STARTS.size():
		var x=463+i*57
		u.panel(x,86,54,9,Color("405475") if i>=level.phase else u.blue)
		if i==level.phase-1:
			u.plate(x-2,83,58,15,hue,4)
			u.mid(str(level.phase),x+27,96,13,u.ink,u.heavy)
	u.delivery.counter(u,local)
	u.plate(18,15,104,36,u.shade)
	for i in u.g.rules.RESPAWNS:
		var color=u.red if i<remaining else Color("45556f")
		var at=Vector2(41+i*29,32)
		u.draw_circle(at+Vector2(-5,-3),6,color,true,-1,true)
		u.draw_circle(at+Vector2(5,-3),6,color,true,-1,true)
		u.draw_colored_polygon([at+Vector2(-10,-.1),at+Vector2(10,-.1),at+Vector2(0,11)],color)
	if watched.hp>0 and level.outside_front(watched.position):
		var at=Vector2(watched.position.x,watched.position.z)
		var bounds=Vector2.ONE*level.radius
		var escape=at.clamp(-bounds,bounds)-at
		var dir=escape.normalized().rotated(u.g.view.camera.rotation.y)
		var tip=Vector2(576,324)+dir*83.
		var base=tip-dir*18
		var wing=dir.orthogonal()*11
		u.draw_colored_polygon([tip,base+wing,base-wing],u.ink)
		u.draw_colored_polygon([tip-dir*3,base+wing*.68,base-wing*.68],u.gold)
		u.plate(482,224,188,30,u.shade)
		u.mid("До границы %d м"%ceili(escape.length()),576,245,16,u.gold,u.heavy)
		u.plate(20,409,220,30,u.red)
		u.txt("−%d ОЗ каждую секунду"%level.DAMAGE[level.phase],33,430,14,u.ink,u.heavy)
