extends Control

const INK=Color("101b30")
const PANEL=Color("101c32ed")
const WHITE=Color("f4faff")
const ICE=Color("85dbff")
const FIRE=Color("ff8563")
const GOLD=Color("ffd573")
const W=156.
const GAP=12.
var game

func in_assault():
	return game and game.ui.active and !game.view.ceremony.flying and game.rules.mode==3 and game.phase=="play" and is_instance_valid(game.rules.assault.level) and game.players.has(game.net.local)

func _process(_dt):
	visible=in_assault()
	if visible:queue_redraw()

func plate(x,y,w,h,cut,col):
	draw_colored_polygon(PackedVector2Array([Vector2(x+cut,y),Vector2(x+w,y),Vector2(x+w-cut,y+h),Vector2(x,y+h)]),col)

func center_text(text,x,y,px,color,bold=false):
	var font=game.ui.heavy if bold else game.ui.font
	draw_string(font,Vector2(x-260,y),text,HORIZONTAL_ALIGNMENT_CENTER,520,px,color)

func objective(s,i,x,y,inside):
	var progress=clampf(s.progress[i],0.,1.)
	var status=s.status[i]
	var team=ICE if s.phase==s.Phase.COUNTER else FIRE
	var held=FIRE if s.phase==s.Phase.COUNTER else ICE
	var stripe=team if s.controlled[i] else held
	var edge=WHITE if inside else Color("829ebbb0")
	plate(x-2,y-1,W+4,44,8,Color("07122399"))
	plate(x,y,W,40,8,edge)
	plate(x+1,y+1,W-2,38,8,PANEL)
	plate(x+3,y+3,45,34,7,stripe)
	center_text(s.code(i),x+25,y+27,19,INK,true)
	# The meter always measures the side currently trying to take the territory.
	var left=x+51
	var percent=floori(progress*100.)
	center_text(str(percent)+"%",x+120,y+20,16,WHITE,true)
	draw_rect(Rect2(left,y+25,88,7),Color("42536b"))
	if progress>0.:
		draw_rect(Rect2(left,y+25,88*progress,7),team)
		draw_rect(Rect2(left+maxf(0.,88*progress-2.),y+25,2,7),WHITE)
	for k in range(1,4):
		draw_rect(Rect2(left+22*k,y+25,1,7),INK)
	var at=Vector2(left+3,y+13)
	if status==s.DONE:
		draw_polyline(PackedVector2Array([at+Vector2(0,0),at+Vector2(5,4),at+Vector2(13,-5)]),team,3,true)
	elif status==s.CONTESTED:
		for k in 3:plate(left+k*7,y+8,7,10,4,GOLD)
	elif status==s.TAKING or (status==s.REVERSING and progress>0):
		var direction=1 if status==s.TAKING else -1
		for k in 2:
			var a=at+Vector2(4+10*k,0)
			draw_polyline(PackedVector2Array([a+Vector2(-3*direction,-5),a+Vector2(3*direction,0),a+Vector2(-3*direction,5)]),team if direction>0 else held,2.5,true)
	else:
		draw_circle(at+Vector2(4,0),4,held,false,2,true)
	if inside:
		var tip=Vector2(x+W*.5,y+39)
		draw_colored_polygon(PackedVector2Array([tip+Vector2(-8,0),tip+Vector2(8,0),tip+Vector2(0,6)]),WHITE)

func notice(text,seconds=-1,color=GOLD,icon=null):
	var width=ceilf(game.ui.font.get_string_size(text,HORIZONTAL_ALIGNMENT_LEFT,-1,17).x)
	var pad=32 if icon else 0
	var clock=62 if seconds>=0 else 0
	var w=width+38+clock+pad
	var x=roundf((size.x-w)*.5)
	var y=roundf(size.y*.5)-96
	plate(x-1,y-1,w+2,37,8,Color("08132190"))
	plate(x,y,w,34,8,PANEL)
	plate(x,y,12,34,8,color)
	if icon:draw_texture_rect(icon,Rect2(x+14,y+3,28,28),false)
	center_text(text,x+21+pad+width*.5,y+23,17,WHITE)
	if clock:
		plate(x+w-65,y+3,61,28,6,color)
		center_text("%d с"%seconds,x+w-34,y+23,16,INK,true)

func reserves(s,y):
	var color=FIRE if s.lives>5 else GOLD
	var x=roundf(size.x*.5)-86
	plate(x-1,y-1,174,27,6,Color("07122399"))
	plate(x,y,172,25,6,Color("819eb9"))
	plate(x+1,y+1,170,23,6,PANEL)
	plate(x+128,y+2,41,21,5,color)
	center_text(str(s.lives),x+148,y+18,15,INK,true)
	center_text("Резерв атаки",x+78,y+17,13,WHITE)
	var at=Vector2(x+19,y+12)
	draw_arc(at,6,-PI*.55,PI*.94,18,color,2,true)
	draw_colored_polygon(PackedVector2Array([at+Vector2(-1,0),at+Vector2(-9,-1),at+Vector2(-6,6)]),color)

# Keep the marker in view even with the objective behind the player.
func pointers(s,shown,inside,has_notice):
	var cam=game.view.camera
	var used=[]
	for i in shown:
		if i in inside:continue
		var target=s.current().zones[i].center()+Vector3.UP*5.
		var eye=cam.to_local(target)
		var point=cam.unproject_position(target) if eye.z<-.1 else Vector2(-1 if eye.x<0. else size.x+1,size.y*.5)
		var side=-1 if point.x<38 else (1 if point.x>size.x-38 else 0)
		point=point.clamp(Vector2(38,136),size-Vector2(38,148)).round()
		# Try nearby rows if the crosshair, a transition banner or another site is in the way.
		var origin=point.y
		for offset in [0,-54,54,-108,108,-162,162,-216,216]:
			point.y=origin+offset
			if point.y<136 or point.y>size.y-148:continue
			var delta=point-size*.5
			if delta.length()<62.:continue
			if has_notice and absf(delta.x)<244 and delta.y>-124 and delta.y<-40:continue
			if !used.any(func(other):return absf(point.x-other.x)<72 and absf(point.y-other.y)<51):break
		used.append(point)
		var hue=FIRE if s.controlled[i]!=(s.phase==s.Phase.COUNTER) else ICE
		plate(point.x-23,point.y-14,46,28,5,hue)
		plate(point.x-21,point.y-12,42,24,4,PANEL)
		center_text(s.code(i),point.x,point.y+6,15,WHITE,true)
		var dir=Vector2(side,0) if side else Vector2.DOWN
		var tip=point+dir*(32 if side else 22)
		draw_colored_polygon(PackedVector2Array([tip,tip-dir*7+dir.orthogonal()*6,tip-dir*7-dir.orthogonal()*6]),hue)

func _draw():
	if !in_assault() or game.prefs.held(11):return
	var s=game.rules.assault
	var local=game.players[game.net.local]
	var player=game.players.get(game.view.watching,local)
	var inside=s.level.occupied(player.position) if player.hp>0 else []
	var shown=[]
	for i in s.progress.size():
		if s.eligible(s.current().zones[i]):shown.append(i)
	var x=roundf((size.x-shown.size()*(W+GAP)+GAP)*.5)
	for i in shown:
		objective(s,i,x,14 if game.msg=="" else 40,i in inside)
		x+=W+GAP
	reserves(s,64 if game.msg=="" else 90)
	if s.phase in [s.Phase.NORMAL,s.Phase.COUNTER] and s.capture.hold_seconds>0 and s.controls_sector():
		var y=96 if game.msg=="" else 122
		var team=1-s.attack if s.phase==s.Phase.COUNTER else s.attack
		var text="Удержите позиции" if local.team==team else "Отбейте точку"
		if s.hold_paused():text="Удержание на паузе"
		plate(size.x*.5-139,y,278,27,6,PANEL)
		center_text(text,size.x*.5-22,y+18,14,WHITE,true)
		center_text("%d с"%ceili(s.capture.hold_seconds-s.hold),size.x*.5+104,y+18,15,GOLD,true)
		plate(size.x*.5-138,y+24,maxf(2.,270*s.hold/s.capture.hold_seconds),3,1,GOLD)
	if game.ui.radial:return
	var outside=local.hp>0 and s.level.outside_front(local.position)
	if player.hp>0 and game.view.aim<.9:pointers(s,shown,inside,outside or s.phase!=s.Phase.NORMAL)
	if outside:
		notice("Вернитесь в зону боевых действий",-1,FIRE)
		return
	var seconds=ceili(s.remaining)
	match s.phase:
		s.Phase.PREPARATION:notice("Подготовка",ceili(game.rules.prep))
		s.Phase.ADVANCE:notice("Переход в сектор "+s.letter(),seconds)
		s.Phase.RETREAT:notice("Отступление в сектор "+s.letter(),seconds)
		s.Phase.COUNTER:
			notice("Перелом    "+("Удерживайте позиции" if local.team==s.attack else "Захватывайте позиции"),seconds,ICE)
