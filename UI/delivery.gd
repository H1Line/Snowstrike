extends RefCounted

const MAP=Rect2(320,68,512,512)
const CLOSE=Rect2(697,592,135,38)
var tablet=preload("res://UI/tablet.gd").new()
const VIOLET=Color("c49bff")
var placing=false
var stage=-1
var tracked={}
var terrain
var map_id=0

func send(u,action,target=Vector2.ZERO):
	var g=u.g
	if g.net.server:g.supply_requested(g.net.local,g.serial,action,target)
	else:g.net.supply.rpc_id(1,g.serial,action,target)

func process(u):
	if u.screen=="delivery":tablet.update()
	var g=u.g
	var p=g.players.get(g.net.local)
	if g.phase!="play" or g.rules.mode!=g.rules.MEGA or !p:
		stage=-1
		placing=false
		return
	var s=g.arena.level.supply
	var order=s.orders.get(p.uid)
	var states={}
	for package in s.packages(p.uid):
		states[package.id]=package.state
		if tracked.get(package.id)!=package.state:
			if package.state==s.FLIGHT:u.feed.post("Дрон вылетел",u.gold)
			else:u.feed.post("Груз доставлен",u.gold,true)
	tracked=states
	var current=order.state if order else -1
	if stage!=current:
		stage=current
		if stage==s.BAG:u.feed.post("Салют получен",VIOLET,true)
		if stage==s.READY:u.feed.post("Салют установлен",u.blue)
	if !u.active or p.hp<=0 or stage!=s.BAG:placing=false
	if u.screen=="delivery" and p.hp<=0:u.show_page("play")
	if u.screen=="salvo" and (p.hp<=0 or !order or order.state!=s.READY or !s.near(p,order)):u.show_page("play")

func input(u,e):
	var g=u.g
	var p=g.players.get(g.net.local)
	if !p or p.hp<=0 or g.phase!="play" or g.rules.mode!=g.rules.MEGA:return false
	var s=g.arena.level.supply
	var order=s.orders.get(p.uid)
	var key=e.physical_keycode if e is InputEventKey and e.pressed and !e.echo else -1
	var click=e is InputEventMouseButton and e.pressed and e.button_index==MOUSE_BUTTON_LEFT
	if u.screen in ["delivery","salvo"]:
		if key in [KEY_ESCAPE,KEY_I] or (click and u.screen=="salvo" and CLOSE.has_point(e.position)):
			u.show_page("play")
		elif u.screen=="delivery":tablet.input(u,e,s,p)
		elif click and u.screen=="salvo" and MAP.has_point(e.position) and order and order.time<=g.rules.time:
			send(u,s.FIRE,(e.position-MAP.get_center())*420./512.)
			u.show_page("play")
		return true
	if !u.active or u.radial:return false
	if key==KEY_I:
		u.show_page("delivery")
		return true
	var package=s.closest_box(p)
	var use=(key!=-1 and key==g.prefs.keys[10]) or (click and g.prefs.keys[10]==0)
	if use and package and s.near(p,package):
		send(u,s.UNPACK)
		return true
	if use:
		var loot=g.arena.level.loot
		var id=loot.aimed(p,g.local_cmd[2],g.local_cmd[3])
		if id:
			send(u,s.PICKUP,Vector2(id,0))
			return true
	if !order:return false
	if key==KEY_6 and order.state==s.BAG:
		placing=!placing
		return true
	if placing:
		if click:
			if s.active(p.team)>=2:u.feed.post("У команды уже две установки",u.gold)
			elif s.site(p,g.local_cmd[2])==null:u.feed.post("Нужна ровная площадка под открытым небом",u.gold)
			else:send(u,s.PLACE,Vector2(g.local_cmd[2],0))
			u.suppress_click=true
			return true
		if key==KEY_ESCAPE or (e is InputEventMouseButton and e.pressed and e.button_index==2):
			placing=false
			return true
		if key in [KEY_1,KEY_2,KEY_3,KEY_4,KEY_5,KEY_G,KEY_Q,KEY_X,KEY_Z,KEY_V] or (e is InputEventMouseButton and e.button_index in [4,5]):placing=false
	if use and order.state==s.READY and s.near(p,order):
		u.show_page("salvo")
		return true
	return false

func gem(u,at):
	var a=at+Vector2(-11,-4)
	var b=at+Vector2(-5,-10)
	var c=at+Vector2(5,-10)
	var d=at+Vector2(11,-4)
	var tip=at+Vector2(0,11)
	u.draw_colored_polygon([a,b,c,d,tip],VIOLET)
	u.draw_colored_polygon([a,b,c,d],Color("f0daff"))
	u.draw_colored_polygon([a,at+Vector2(4,-4),tip],Color("8654ed"))
	u.draw_colored_polygon([at+Vector2(-4,-4),at+Vector2(4,-4),tip],Color("5232bb"))

func counter(u,p):
	u.plate(126,15,93,36,u.shade)
	gem(u,Vector2(150,33))
	u.mid(u.g.arena.level.supply.balance(p.uid),185,39,18,u.snow,u.heavy)

func hud(u,p):
	var s=u.g.arena.level.supply
	var order=s.orders.get(p.uid)
	var box_at=s.closest_box(p)
	if box_at and (s.near(p,box_at) or !s.near(p,order)):order=box_at
	var now=u.g.rules.time
	for shot in s.shots.values():
		if shot[3]!=p.team and Vector2(shot[1].x-p.position.x,shot[1].z-p.position.z).length()<12:
			u.plate(414,125,324,37,u.red)
			u.txt("САЛЮТ",440,151,21,u.ink,u.heavy)
			u.plate(631,130,91,27,u.ink,5)
			u.mid("%d с"%maxi(0,ceili(shot[2]+s.FUSE-now)),676,150,17,u.snow,u.heavy)
			break
	var timers=[]
	for package in s.flights(p.uid):timers.append(maxi(0,ceili(package.time-now)))
	timers.sort()
	for j in timers.size():
		var x=22+j*115
		u.plate(x,57,110,29,u.shade)
		u.txt("Дрон",x+10,77,14,u.snow)
		u.right("%d с"%timers[j],x+99,77,15,u.gold,u.heavy)
	var loot=u.g.arena.level.loot
	var id=loot.aimed(p,u.g.local_cmd[2],u.g.local_cmd[3])
	if id and !(box_at and s.near(p,box_at)):
		var weapon=loot.items[id][0]
		var previous=u.C.at_slot(p.owned,u.C.slot_for(weapon))
		var action="Подобрать " if previous<0 else "Заменить "+u.C.items[previous].title+" на "
		u.plate(354,389,444,36,u.shade)
		u.plate(365,394,38,26,u.gold,4)
		u.mid(u.g.prefs.key(10),384,413,15,u.ink,u.heavy)
		u.mid(action+u.C.items[weapon].title,594,413,16,u.snow,u.heavy)
		return
	if !order:return
	var hint=""
	var key=""
	match order.state:
		s.BOX,s.READY:
			var box=order.state==s.BOX
			var label="Груз" if box else "Салют"
			if s.near(p,order):
				key=u.g.prefs.key(10)
				hint="Распаковать груз" if box else "Открыть карту наведения"
			else:
				u.world_tag(order.pos+Vector3.UP*(1.55 if box else 2.8),label,u.gold,null,"%d м"%roundi(p.position.distance_to(order.pos)))
				var dir=Vector2(order.pos.x-p.position.x,order.pos.z-p.position.z).normalized().rotated(u.g.view.camera.rotation.y)
				var a=Vector2(576,324)+dir*88
				u.draw_colored_polygon([a+dir*11,a+dir.orthogonal()*7,a-dir.orthogonal()*7],u.gold)
		s.BAG:
			key="ЛКМ" if placing else "6"
			hint="Установить Салют" if placing else "Выбрать Салют"
	if hint!="":
		var key_width=u.heavy.get_string_size(key,HORIZONTAL_ALIGNMENT_LEFT,-1,14).x+20
		var width=u.heavy.get_string_size(hint,HORIZONTAL_ALIGNMENT_LEFT,-1,16).x+key_width+36
		u.plate(576-width*.5,449,width,32,u.shade)
		u.badge(key,584-width*.5,453,key_width,24,u.gold)
		u.mid(hint,576+key_width*.5,471,16,u.snow,u.heavy)

func draw(u):
	var p=u.g.players.get(u.g.net.local)
	if !p:return
	var s=u.g.arena.level.supply
	var order=s.orders.get(p.uid)
	u.panel(0,0,1152,648,Color("101010bd"))
	if u.screen=="salvo":
		if order:targeting(u,p,order)
		return
	tablet.draw(u,s,p)

func project(pos):
	return MAP.get_center()+Vector2(pos.x,pos.z)*512./420.

func bake(level):
	map_id=level.get_instance_id()
	var img=Image.create(512,512,false,Image.FORMAT_RGBA8)
	img.fill(Color("243855"))
	for town in level.get_node("Geometry").get_children():
		for node in town.get_children():
			var visual=node.get_node_or_null("Visual")
			var hill=node is MeshInstance3D and node.mesh is CylinderMesh
			if hill:visual=node
			if !visual:continue
			var box=visual.global_transform*visual.get_aabb()
			var size=Vector2(box.size.x,box.size.z)*512./420.
			var at=project(box.position)-MAP.position
			var id=node.scene_file_path.get_file().get_basename()
			if id=="Fence24" and maxf(absf(node.global_position.x),absf(node.global_position.z))>=210:continue
			if hill or id in ["Birch","Fir","Spruce"]:
				var radius=size.x*.5
				for y in range(-int(radius),int(radius)+1):
					var half=sqrt(maxf(0.,radius*radius-y*y))
					img.fill_rect(Rect2i(int(at.x+radius-half),int(at.y+radius+y),maxi(1,int(half*2)),1),Color("385072") if hill else Color("386269"))
			elif size.x*size.y>9:
				var rect=Rect2i(at,size.max(Vector2.ONE))
				img.fill_rect(rect,Color("7ca2c8") if id=="Floe" else Color("8395b2"))
				if rect.size.x>5 and rect.size.y>5:img.fill_rect(rect.grow(-1),Color("506685"))
	terrain=ImageTexture.create_from_image(img)

func marker(u,at,kind,yaw=0.):
	var color=[u.snow,u.blue,u.gold,VIOLET][kind]
	if kind==0:
		u.draw_colored_polygon([at+Vector2(0,-8).rotated(-yaw),at+Vector2(7,6).rotated(-yaw),at+Vector2(0,3).rotated(-yaw),at+Vector2(-7,6).rotated(-yaw)],color)
	elif kind==1:
		u.draw_circle(at,6,u.ink)
		u.draw_circle(at,4,color)
	elif kind==2:
		u.draw_rect(Rect2(at-Vector2(3,3),Vector2(6,6)),color)
	else:
		u.draw_colored_polygon([at+Vector2.UP*8,at+Vector2.RIGHT*8,at+Vector2.DOWN*8,at+Vector2.LEFT*8],color)
		u.draw_circle(at,3,u.ink)

func targeting(u,p,order):
	var level=u.g.arena.level
	var s=level.supply
	if map_id!=level.get_instance_id():bake(level)
	for j in 4:
		var x=[320,404,541,690][j]
		u.plate(x,18,[81,134,146,142][j],38,u.shade)
		marker(u,Vector2(x+20,37),j)
		u.txt(["Вы","Союзники","Постройки","Установки"][j],x+34,43,15,u.snow,u.heavy)
	u.draw_texture(terrain,MAP.position)
	var margin=256*(1.-level.radius/210.)
	if margin>0:
		u.draw_rect(MAP.grow(-margin*.5),Color("b1d5ff44"),false,margin)
		u.draw_rect(MAP.grow(-margin),u.blue,false,1)
	var mouse=u.get_local_mouse_position()
	var hover=MAP.has_point(mouse)
	var cell=Vector2i((mouse-MAP.position)/64)
	for x in 8:
		for y in 8:
			var corner=MAP.position+Vector2(x,y)*64
			var hot=hover and cell==Vector2i(x,y)
			if hot:u.draw_rect(Rect2(corner,Vector2(64,64)),Color("ffcc5033"))
			if x>0:u.line(corner,corner+Vector2.DOWN*64,Color("c6deff55"),1)
			if y>0:u.line(corner,corner+Vector2.RIGHT*64,Color("c6deff55"),1)
			var label="ABCDEFGH"[x]+str(y+1)
			u.draw_string_outline(u.heavy,corner+Vector2(5,15),label,HORIZONTAL_ALIGNMENT_LEFT,-1,12,3,u.ink)
			u.txt(label,corner.x+5,corner.y+15,12,u.gold if hot else Color("c2d3e9"),u.heavy)
	for key in level.timber.pieces:
		var pos=project(level.timber.location(key))
		u.panel(pos.x-2,pos.y-2,4,4,u.gold)
	for device in u.g.snow.field.units.values():marker(u,project(device.body.position),2)
	for ally in s.orders.values():
		if ally.team==p.team and ally.state==s.READY:marker(u,project(ally.pos),3)
	for ally in u.g.players.values():
		if ally.team==p.team and ally.hp>0 and ally!=p:marker(u,project(ally.position),1)
	marker(u,project(p.position),0,p.yaw)
	var left=maxi(0,ceili(order.time-u.g.rules.time))
	if hover:
		var radius=s.RADIUS*512/420
		u.draw_circle(mouse,radius,Color("ff734666"))
		u.draw_circle(mouse,radius,u.red if !left else u.soft,false,2,true)
		u.draw_circle(mouse,2,u.snow)
	u.plate(320,592,159,38,u.shade)
	var tint=u.snow if !left else u.soft
	u.draw_arc(Vector2(343,607),8,PI,TAU,12,tint,2,true)
	u.draw_arc(Vector2(343,615),8,0,PI,12,tint,2,true)
	for x in [335,351]:u.line(Vector2(x,607),Vector2(x,615),tint,2)
	u.line(Vector2(335,609),Vector2(351,609),tint,2)
	u.draw_colored_polygon([Vector2(335,609),Vector2(336,604),Vector2(339,600),Vector2(343,600),Vector2(343,609)],u.gold)
	u.txt("Залп",365,617,16,tint,u.heavy)
	for j in 2:u.plate(423+j*20,604,17,14,u.gold if j<order.charges else Color("545454"),3)
	if left:
		u.plate(517,592,118,38,u.shade)
		u.plate(524,621,104*(1.-(order.time-u.g.rules.time)/s.COOLDOWN),4,u.gold,2)
		u.mid("%d с"%left,576,616,16,u.gold,u.heavy)
	u.plate(CLOSE.position.x,592,135,38,u.shade)
	u.plate(706,599,41,24,u.snow,4)
	u.mid("Esc",726,616,14,u.ink,u.heavy)
	u.txt("Выход",756,617,16,u.snow,u.heavy)
