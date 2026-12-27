extends Node3D

enum { BUY, UNPACK, PLACE, FIRE, BUY_HEAL, PICKUP }
enum { FLIGHT, BOX, BAG, READY, SPENT }
const PRICE=100
const START=20
const HEAL_PRICE=20
const HEAL_LIMIT=3
const DRONES=2
const COOLDOWN=30.
const FUSE=3.2
const RADIUS=8.
const OFFSETS=[Vector3.ZERO,Vector3(3,0,2),Vector3(-3,0,-2),Vector3(-2,0,3),Vector3(2,0,-3)]
var wallet={}
var assists={}
var salvage={}
var orders={}
var healing={}
var sequence=0
var shots={}
var requests={}
var art=preload("res://Maps/supply_art.gd").new()

func clear():
	wallet.clear()
	assists.clear()
	salvage.clear()
	orders.clear()
	healing.clear()
	shots.clear()
	requests.clear()
	art.clear()

func pack():
	return [wallet,orders,shots,healing]

func read(data):
	wallet=data[0]
	orders=data[1]
	shots=data[2]
	healing=data[3]

func packages(id):
	var result=[]
	var order=orders.get(id)
	if order and order.state in [FLIGHT,BOX]:result.append(order)
	for box in healing.values():
		if box.owner==id:result.append(box)
	return result

func flights(id):
	return packages(id).filter(func(box):return box.state==FLIGHT)

func heal_limit(p):
	var space=p.HEAL_CHARGES-p.heals
	for box in healing.values():
		if box.owner==p.uid:space-=box.charges
	return clampi(space,0,HEAL_LIMIT)

func closest_box(p):
	var result=null
	for box in packages(p.uid):
		if box.state!=BOX:continue
		if !result or p.position.distance_squared_to(box.pos)<p.position.distance_squared_to(result.pos):result=box
	return result

func balance(id):
	return wallet.get(id,START)

func award(id,amount):
	wallet[id]=balance(id)+amount

func destroyed(attacker,team):
	if !attacker or attacker.team==team or salvage.get(attacker.uid,0)>=6:return
	salvage[attacker.uid]=salvage.get(attacker.uid,0)+1
	award(attacker.uid,5)

func hit(g,p,source,amount):
	var enemy=g.players.get(source)
	if enemy and enemy.team!=p.team:
		if !assists.has(p.uid):assists[p.uid]={}
		var hits=assists[p.uid]
		var old=hits.get(source,[0,0.])
		hits[source]=[amount+(old[0] if old[1]>=g.rules.time else 0),g.rules.time+10.]
		if !p.hp:award(source,40)
	if p.hp:return
	for id in assists.get(p.uid,{}):
		var credit=assists[p.uid][id]
		if id!=source and credit[0]>=25 and credit[1]>=g.rules.time and g.players.has(id):award(id,15)
	assists.erase(p.uid)

func active(team):
	var count=0
	for order in orders.values():
		if order.team==team and order.state==READY:count+=1
	return count

func near(p,order):
	if !order or order.state not in [BOX,READY] or p.position.distance_to(order.pos)>3.4:return false
	return get_world_3d().direct_space_state.intersect_ray(PhysicsRayQueryParameters3D.create(p.eye(),order.pos+Vector3.UP*.65,1)).is_empty()

# Launchers need a permanent, level base and open sky.
func site(p,yaw):
	var space=get_world_3d().direct_space_state
	var at=p.position+Vector3.FORWARD.rotated(Vector3.UP,yaw)*2.65
	if maxf(absf(at.x),absf(at.z))>208:return null
	var floor_hit=space.intersect_ray(PhysicsRayQueryParameters3D.create(at+Vector3.UP*.8,at-Vector3.UP*2.,1))
	if !floor_hit:return null
	var point=floor_hit.position
	if space.intersect_ray(PhysicsRayQueryParameters3D.create(p.eye(),point+Vector3.UP*.6,1)):return null
	for offset in [Vector3.ZERO,Vector3(.66,0,.66),Vector3(-.66,0,-.66),Vector3(.66,0,-.66),Vector3(-.66,0,.66)]:
		var pos=point+offset
		var r=space.intersect_ray(PhysicsRayQueryParameters3D.create(pos+Vector3.UP*90,pos-Vector3.UP*.12,1))
		if !r or absf(r.position.y-point.y)>.1 or r.normal.y<.96 or r.collider.has_meta("timber") or r.collider.has_meta("placed"):return null
	for jump in get_parent().pads:
		if point.distance_to(jump.global_position)<3.:return null
	for order in orders.values():
		if order.state in [BOX,READY] and point.distance_to(order.pos)<2.2:return null
	return point

func reject(g,id,text):
	var event=["text",text]
	if id==g.net.local:g.feedback.emit(event)
	elif id>0 and g.net.online:g.net.notice.rpc_id(id,event)

func request(g,p,action,target):
	var id=p.uid
	var now=g.rules.time
	if now<requests.get(Vector2i(id,action),-1.):return
	requests[Vector2i(id,action)]=now+.12
	var order=orders.get(id)
	match action:
		PICKUP:
			var loot=get_parent().loot
			if target.x<1 or target.x>loot.sequence or target.x!=floorf(target.x):return
			loot.take(p,int(target.x))
			if id==g.net.local and g.local_cmd[5] not in p.owned:g.local_cmd[5]=p.slot
		BUY,BUY_HEAL:
			if flights(id).size()>=DRONES:return
			var count=0
			if action==BUY_HEAL:
				if target.x<1 or target.x>heal_limit(p) or target.x!=floorf(target.x):return
				count=int(target.x)
			elif order or active(p.team)>=2:return
			var cost=count*HEAL_PRICE if count else PRICE
			if balance(id)<cost:return
			award(id,-cost)
			var duration=randi_range(15,35)
			var angle=roundf(atan2(p.position.x,p.position.z)/(PI/2))*PI/2
			sequence+=1
			var package={"id":sequence,"owner":id,"state":FLIGHT,"pos":p.position,"time":now+duration,"duration":duration,"origin":Vector3(0,48,235).rotated(Vector3.UP,angle),"charges":count if count else 2,"team":p.team}
			if count:healing[sequence]=package
			else:orders[id]=package
		UNPACK:
			var package=closest_box(p)
			if !package or package.state!=BOX or !near(p,package):return
			if healing.has(package.id):
				var received=mini(package.charges,p.HEAL_CHARGES-p.heals)
				p.heals+=received
				award(id,(package.charges-received)*HEAL_PRICE)
				healing.erase(package.id)
			else:package.state=BAG
		PLACE:
			if !order or order.state!=BAG:return
			if active(p.team)>=2:
				reject(g,id,"У команды уже две установки")
				return
			var point=site(p,target.x)
			if point==null:
				reject(g,id,"Нет места для установки")
				return
			order.pos=point
			order.state=READY
			order.time=now
		FIRE:
			if !order or order.state!=READY or !near(p,order) or now<order.time or order.charges<=0:return
			if maxf(absf(target.x),absf(target.y))>210.:return
			var start=order.pos+Vector3.UP*.1
			if get_world_3d().direct_space_state.intersect_ray(PhysicsRayQueryParameters3D.create(start,start+Vector3.UP*90,1)):
				reject(g,id,"Над установкой препятствие")
				return
			var aim=get_parent().surface(Vector3(target.x,0,target.y))
			shots[id]=[order.pos+Vector3.UP,aim,now,p.team]
			order.charges-=1
			order.time=now+COOLDOWN
			if order.charges==0:order.state=SPENT

func step(g):
	var now=g.rules.time
	for group in [orders,healing]:
		for id in group.keys():
			var order=group[id]
			var p=g.players.get(order.owner)
			if !p or (p.hp<=0 and p.wait<0):
				group.erase(id)
			elif order.state==FLIGHT and now>=order.time and p.hp>0:
				order.pos=p.position
				order.state=BOX
	for id in shots.keys():
		var shot=shots[id]
		if now<shot[2]+FUSE:continue
		shots.erase(id)
		var center=get_parent().surface(shot[1])
		g.say(["salvo",center,shot[3]])
		var space=get_world_3d().direct_space_state
		for p in g.players.values():
			if p.hp<=0 or p.team==shot[3] or p.effects.times.has("shield"):continue
			var delta=p.position-center
			if delta.length()>RADIUS:continue
			if space.intersect_ray(PhysicsRayQueryParameters3D.create(center+Vector3.UP*.4,p.eye(),1)):continue
			g.damage(p,roundi(115.-delta.length()*12.),id)
		var timber=get_parent().timber
		for key in timber.pieces.keys():
			if timber.location(key).distance_to(center)<6.:timber.damage(key,75,g.players.get(id))
