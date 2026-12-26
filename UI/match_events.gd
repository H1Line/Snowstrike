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
		item.y=lerpf(item.y,rows[lane]*36.,1.-exp(-dt*19.))
		rows[lane]+=1

func banner(u,text,color,seconds=-1,y=219,alpha=1.,major=true):
	var label=text+("    %d с"%seconds if seconds>=0 else "")
	var px=17 if major else 15
	var w=ceilf(u.font.get_string_size(label,HORIZONTAL_ALIGNMENT_LEFT,-1,px).x)+40
	var x=roundf(576-w*.5) if major else 1136-w+roundf((1.-alpha)*22)
	u.plate(x,y,w,33,Color(u.shade,.93*alpha))
	u.plate(x,y,12,33,Color(color,alpha))
	u.txt(label,x+21,y+22,px,Color(u.snow,alpha))

func draw(u):
	for item in items:
		var alpha=smoothstep(0.,.2,item.age)*smoothstep(0.,.35,item.duration-item.age)
		var y=roundf(180-item.y-(1.-alpha)*12) if item.major else roundf(17+item.y)
		var text=item.text+("  ×%d"%item.count if item.count>1 else "")
		banner(u,text,item.color,-1,y,alpha,item.major)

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
	u.plate(367,15,104,36,u.shade)
	for i in u.g.rules.RESPAWNS:
		var color=u.red if i<remaining else Color("45556f")
		var at=Vector2(390+i*29,32)
		u.draw_circle(at+Vector2(-5,-3),6,color,true,-1,true)
		u.draw_circle(at+Vector2(5,-3),6,color,true,-1,true)
		u.draw_colored_polygon([at+Vector2(-10,-.1),at+Vector2(10,-.1),at+Vector2(0,11)],color)
	if watched.hp>0 and level.outside_front(watched.position):
		var distance=ceili(maxf(absf(watched.position.x),absf(watched.position.z))-level.radius)
		banner(u,"Метель   −%d ОЗ/с    ·    До границы %d м"%[level.DAMAGE[level.phase],distance],u.red)
