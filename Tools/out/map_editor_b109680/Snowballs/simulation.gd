extends RefCounted
const C=preload("res://Inventory/catalog.gd")
var balls={}
var clouds={}
var serial=0
signal impact(pos,kind,surface)
signal hit(target,amount,owner)
const multipliers=[1.0,1.22,0.0,0.68,0.82,0.55]

func obscured(a,b):
	for cloud in clouds.values():
		var center=cloud[0]+Vector3.UP*.8
		if center.distance_to(Geometry3D.get_closest_point_to_segment(center,a,b))<2.1:return true
	return false

const lifetime=3.8
const tick_time=1.0/60

static func contact(space,origin,end,ignored,kind,team):
	var q=PhysicsRayQueryParameters3D.create(origin,end,3,ignored)
	var r=space.intersect_ray(q)
	while r:
		var obj=r.collider
		if (kind==1 and obj.is_in_group("soft")) or (obj is CharacterBody3D and (obj.hp<=0 or (obj.team==team and kind!=2))):
			ignored.append(obj.get_rid())
			q.exclude=ignored
			r=space.intersect_ray(q)
		else:
			break
	return r

static func orientation(p):
	return Basis(Vector3.UP,p.yaw)*Basis(Vector3.RIGHT,p.pitch)

static func advance(origin,velocity,gravity,dt):
	return origin+velocity*dt-Vector3.UP*(.5*gravity*dt*dt)

# Trace a deterministic hand throw against the current physics tick.
# Ignore lists are local so the preview never changes a live projectile.
func preview(p,space):
	var it=C.items[7]
	var pos=p.eye()
	var v=orientation(p)*Vector3.FORWARD*it.speed
	var ignored=[p.get_rid()]
	var remaining=lifetime
	while remaining>tick_time:
		remaining-=tick_time
		var end=advance(pos,v,it.gravity,tick_time)
		var r=contact(space,pos,end,ignored,p.kind,p.team)
		if r:return {"point":r.position,"normal":r.normal}
		v.y-=it.gravity*tick_time
		pos=end
	return {"point":pos,"normal":Vector3.ZERO}

func launch(p,strength=0.0):
	var it=C.items[p.slot]
	if p.cool>0 or p.refill>0 or p.available()<=0 or p.hp<=0:
		return false
	p.effects.times.erase("shield")
	if p.slot!=7:p.stock[p.slot]-=1
	p.bag[p.kind]-=1
	p.cool=it.delay
	p.shots+=1
	var power=it.power
	if p.slot==7 and p.kind!=2:power+=roundi(18*clampf(strength,0,1))
	var basis=orientation(p)
	for n in it.count:
		var dir=Vector3(randf_range(-1,1)*it.scatter,randf_range(-1,1)*it.scatter,-1)
		serial+=1
		balls[serial]=[p.eye(),basis*dir.normalized()*it.speed,it.gravity,p.kind,p.uid,p.slot,lifetime,[p.get_rid()],power]
	return true

func affect(p,k,power,owner,team):
	if p.hp<=0:
		return
	if k==2:
		if p.team==team:
			p.hp=mini(100,p.hp+power+4)
		return
	if p.team==team or p.effects.times.has("shield"):
		return
	if k==3:
		p.effects.apply("lemon",owner)
	if k==4:
		p.effects.apply("cold")
	var factor=[1.0,1.22,0.0,0.68,0.82,0.55][k]
	hit.emit(p,maxi(1,roundi(power*factor)),owner)

func step(dt,space,players):
	for id in clouds.keys():
		clouds[id][1]-=dt
		if clouds[id][1]<=0:
			clouds.erase(id)
	for id in balls.keys():
		var a=balls[id]
		a[6]-=dt
		if a[6]<=0 or !players.has(a[4]):
			balls.erase(id)
			continue
		var team=players[a[4]].team
		var end=advance(a[0],a[1],a[2],dt)
		a[1].y-=a[2]*dt
		var r=contact(space,a[0],end,a[7],a[3],team)
		if !r:
			a[0]=end
			continue
		balls.erase(id)
		var k=a[3]
		impact.emit(r.position,k,"hit" if r.collider is CharacterBody3D else ("glass" if r.collider.is_in_group("ice") else "snow"))
		if k==5:
			clouds[id]=[r.position,3.2]
		var power=a[8]
		var object=r.collider.get_parent()
		if object and object.has_method("hit_snow") and object.level and object.section in object.level.allowed:
			object.hit_snow(power)
		if r.collider is CharacterBody3D:
			affect(r.collider,k,power,a[4],team)
		if a[5]==6:
			for p in players.values():
				var d=p.eye().distance_to(r.position)
				if p!=r.collider and d<3.6 and !space.intersect_ray(PhysicsRayQueryParameters3D.create(r.position+r.normal*0.06,p.eye(),1)):
					affect(p,k,roundi(power*(1-d/3.6)),a[4],team)

func kind_of(id):
	var a=balls[id]
	return a[1] if a.size()<=3 else a[3]

func snapshot():
	var out={}
	for id in balls:
		var a=balls[id]
		out[id]=[a[0],kind_of(id),a[1]]
	return out
