extends RefCounted
const C=preload("res://Inventory/catalog.gd")
var balls={}
var clouds={}
var field=preload("res://Snowballs/field.gd").new()
var serial=0
signal impact(pos,kind,surface)
signal hit(target,amount,owner,headshot)
const multipliers=[1.0,1.22,0.0,0.68,0.82,0.0,1.0]
const BLAST_RADIUS=5.
const GRENADE_SPEED=25.
const GRENADE_GRAVITY=16.
const REBOUNDS=4

func obscured(a,b):
	for cloud in clouds.values():
		var center=cloud[0]
		if center.distance_to(Geometry3D.get_closest_point_to_segment(center,a,b))<=BLAST_RADIUS:return true
	return false

const lifetime=3.8
const tick_time=1.0/60

const RADIUS=.11 # orb meshes are 22 cm across
const MAX_REWIND=18 # 300 ms including interpolation, limited by measured RTT
var preview_only=false

func rewind_for(p):
	if preview_only or p.slot in C.PODS or p.slot==C.GUIDED:return 0
	# Local hosts and bots see live physics. Commands without a render
	# timestamp retain the conservative one-way catch-up.
	if !p.view_age:return clampi(roundi(p.ping*.03),0,5)
	# Slow arcing projectiles must still leave time to dodge.
	return mini(p.view_age,9 if p.slot==7 else MAX_REWIND)

# Return the first fraction of the segment that enters a circle/sphere.
# A negative root means the whole segment missed unless it started inside.
static func entry(offset:Vector3,delta:Vector3,radius:float)->float:
	var c=offset.length_squared()-radius*radius
	if c<=0.:return 0.
	var a=delta.length_squared()
	var b=offset.dot(delta)
	if a<0.0000000001 or b>=0. or b*b<a*c:return INF
	return c/(-b+sqrt(b*b-a*c))

# Sweep the snowball relative to an upright moving capsule, including its caps.
static func player_contact(start:Vector3,end:Vector3,bottom:float,top:float)->float:
	var radius=bottom+RADIUS
	var delta=end-start
	var flat=Vector3(start.x,0,start.z)
	var t=entry(flat,Vector3(delta.x,0,delta.z),radius)
	if t>1.:return INF
	var y=start.y+t*delta.y
	if y>=bottom and y<=top:return t
	return entry(start-Vector3.UP*(bottom if y<bottom else top),delta,radius)

static func contact(space,origin:Vector3,end:Vector3,ignored,kind,team,targets,rewind=0,moving=false):
	var q=PhysicsRayQueryParameters3D.create(origin,end,1,ignored)
	q.hit_from_inside=true
	var r=space.intersect_ray(q)
	while r and kind==1 and r.collider.is_in_group("soft"):
		ignored.append(r.collider.get_rid())
		q.exclude=ignored
		r=space.intersect_ray(q)
	var fraction=origin.distance_to(r.position)/maxf(.00001,origin.distance_to(end)) if r else 1.00001
	if targets.is_empty():return r
	var friendly=kind==2 or kind==C.TRANSFER or kind==C.BOUNCE
	var delta=end-origin
	for target in targets:
		if target.hp<=0 or (!friendly and target.team==team):continue
		if friendly and target.get_rid()==ignored[0]:continue
		var now:Vector3=target.position
		var prev:Vector3=now
		var history:Array=target.history
		var index=-1
		if moving and !history.is_empty():
			index=maxi(0,history.size()-1-rewind)
			now=history[index][0]
			prev=history[maxi(0,index-1)][0]
		var start=origin-prev
		var relative=delta+prev-now
		var radius:float=target.hull.radius
		if absf(start.x)>radius+RADIUS+absf(relative.x) or absf(start.z)>radius+RADIUS+absf(relative.z):continue
		var height:float=history[index][1] if index>=0 else target.hull.height
		var t=player_contact(start,end-now,radius,height-radius)
		if t>1. or t>=fraction:continue
		var center=origin.lerp(end,t)
		var axis=prev.lerp(now,t)
		var head_base=axis.y+height-.44
		axis.y=clampf(center.y,axis.y+radius,axis.y+height-radius)
		var normal=(center-axis).normalized()
		# Use the actual contact on the rewound capsule, including crouched targets.
		r={"position":center,"normal":normal,"collider":target,"head":center.y-normal.y*RADIUS>=head_base}
		fraction=t
	return r

static func orientation(p):
	return Basis(Vector3.UP,p.yaw)*Basis(Vector3.RIGHT,p.pitch)

static func hand_velocity(p,speed):
	var horizontal=Vector3(p.velocity.x,0,p.velocity.z)
	return orientation(p)*Vector3.FORWARD*speed+(horizontal*.2).limit_length(2.)

static func advance(origin,velocity,gravity,dt):
	return origin+velocity*dt-Vector3.UP*(.5*gravity*dt*dt)

# Trace a deterministic hand throw against the current physics tick.
# Ignore lists are local so the preview never changes a live projectile.
func preview(p,space):
	var it=C.items[p.slot]
	var pos=p.eye()
	var grenade=p.slot==7 and p.kind in C.GRENADES
	var v=hand_velocity(p,GRENADE_SPEED if grenade else it.speed)
	var gravity=GRENADE_GRAVITY if grenade else it.gravity
	var targets=[] if p.slot in C.PODS else p.targets()
	var ignored=[p.get_rid()]
	var remaining=lifetime
	while remaining>tick_time:
		remaining-=tick_time
		var end=advance(pos,v,gravity,tick_time)
		var r=contact(space,pos,end,ignored,0 if p.slot in C.PODS else p.kind,p.team,targets)
		if r:return {"point":r.position,"normal":r.normal}
		v.y-=gravity*tick_time
		pos=end
	return {"point":pos,"normal":Vector3.ZERO}

func launch(p,strength=0.0):
	var it=C.items[p.slot]
	if p.slot!=C.ICICLE and p.slot not in C.SPECIAL_AMMO and !C.accepts(p.slot,p.kind):return false
	if p.cool>0 or p.refill>0 or p.available()<=0 or p.hp<=0:
		return false
	p.effects.times.erase("shield")
	if p.slot==C.ICICLE:
		p.cool=it.delay
		p.shots+=1
		if preview_only:return true
		var end=p.eye()+orientation(p)*Vector3.FORWARD*C.MELEE_RANGE
		# Melee runs before this tick's history is recorded.
		var age=rewind_for(p)
		var r=contact(p.get_world_3d().direct_space_state,p.eye(),end,[p.get_rid()],0,p.team,p.targets(),maxi(0,age-1),age>0)
		if r:
			impact.emit(r.position,1,"glass")
			if r.collider is CharacterBody3D:affect(r.collider,0,it.power,p.uid,p.team)
			elif r.collider.has_meta("timber"):r.collider.get_parent().damage(r.collider.get_meta("timber"),it.power,p)
			elif r.collider.has_meta("placed"):field.damage(r.collider.get_meta("placed"),p.team,it.power)
		return true
	if p.slot==C.ROCKET:p.charges-=1
	if p.slot!=7 and p.slot not in C.SPECIAL_AMMO:p.stock[p.slot]-=1
	var kind=0 if p.slot in C.SPECIAL_AMMO else p.kind
	if kind!=0:p.bag[kind]-=1
	p.cool=it.delay
	# Keep the original rapid-tap cadence, but move the wait after release.
	if p.slot==7:p.cool+=maxi(0,p.WIND_MIN-p.wind_ticks)*tick_time
	p.shots+=1
	var power=it.power
	if p.slot==7 and p.kind!=2:power+=roundi(18*clampf(strength,0,1))
	var grenade=kind in C.GRENADES
	if grenade:p.cool=.85
	if preview_only and !C.throwable(p.slot):return true
	var basis=orientation(p)
	var rewind=rewind_for(p)
	for n in it.count:
		var velocity:Vector3
		if C.throwable(p.slot):velocity=hand_velocity(p,GRENADE_SPEED if grenade else it.speed)
		else:
			var dir=Vector3.FORWARD
			if it.count>1:
				if n>0:dir+=Vector3.RIGHT.rotated(Vector3.BACK,TAU*(n-1)/(it.count-1))*it.scatter
			elif it.scatter>0:
				dir+=Vector3(randf_range(-1,1),randf_range(-1,1),0)*it.scatter
			velocity=basis*dir.normalized()*it.speed
		serial+=1
		balls[serial]=[p.eye(),velocity,GRENADE_GRAVITY if grenade else it.gravity,kind,p.uid,p.slot,lifetime,[p.get_rid()],power,rewind,p.cmd[0]]
		if p.slot==C.GUIDED:
			var ball=balls[serial]
			ball[9]=0
			var lock=acquire(p,velocity)
			if lock and randf()<dive_chance(lock.distance):
				# A failed close launch hits the terrain through the regular sweep.
				ball[1]=(Vector3.DOWN+velocity.normalized()*.20).normalized()*it.speed
				ball[2]=12.
				lock=null
			ball.append(lock)
		if kind==C.BOUNCE:
			if balls[serial].size()==11:balls[serial].append(null)
			balls[serial].append(REBOUNDS)
	return true

const ALERT_RANGE=24.
const CLOSE_RANGE=7.
const TURN_RATE=2.45
const RESPONSE=8.
const CRUISE_SPEED=17.
const MIN_SPEED=9.
const TURN_DRAG=.52
const RESPONSE_KEYS=[KEY_G,KEY_H,KEY_J,KEY_K,KEY_L,KEY_T,KEY_Y,KEY_U,KEY_I,KEY_O,KEY_P,KEY_Z,KEY_X,KEY_V,KEY_B,KEY_N,KEY_M,KEY_Q]

static func dive_chance(distance):
	return .35*(1.-smoothstep(1.,CLOSE_RANGE,distance))

static func chest(p):
	return p.position+Vector3.UP*(p.get_node("Hull").shape.height*.61)

# Choose once at the muzzle. A lost or deflected shot never reacquires.
func acquire(p,velocity):
	var start=p.eye()
	var forward=velocity.normalized()
	var space=p.get_world_3d().direct_space_state
	var best=cos(deg_to_rad(11.))
	var lock=null
	for other in p.targets():
		if other.team==p.team or other.hp<=0:continue
		var point=chest(other)
		var offset=point-start
		# At arm's length, aiming at the head must also count as a close launch.
		if offset.length_squared()<CLOSE_RANGE*CLOSE_RANGE:
			point.y=clampf(start.y+forward.y*offset.length(),other.position.y+.34,other.eye().y)
			offset=point-start
		var score=forward.dot(offset.normalized())
		if score<=best or offset.length_squared()>60.*60.:continue
		if obscured(start,point) or space.intersect_ray(PhysicsRayQueryParameters3D.create(start,point,1)):continue
		best=score
		lock={"target":other.uid,"key":0,"distance":offset.length()}
	return lock

func guide(a,players,team,dt):
	var lock=a[11]
	var target=players.get(lock.target)
	if !target or target.hp<=0 or target.team==team:
		a[11]=null
		return
	var offset=chest(target)-a[0]
	var velocity:Vector3=a[1]
	var distance=offset.length()
	var angle=velocity.angle_to(offset)
	# Once a crossing target opens the range outside the steering cone,
	# keep flying on the last heading instead of looping back behind them.
	if velocity.dot(offset)<=0. or (distance>lock.distance and angle>deg_to_rad(38.)):
		a[11]=null
		return
	lock.distance=distance
	if !lock.key and distance<=ALERT_RANGE:lock.key=RESPONSE_KEYS.pick_random()
	# A short launch boost decays even in straight flight. Steering lags
	# behind evasive motion and costs speed per radian, independent of tick rate.
	var turn=minf(angle*(1.-exp(-RESPONSE*dt)),TURN_RATE*dt)
	var speed=velocity.length()
	if speed>CRUISE_SPEED:speed=maxf(CRUISE_SPEED,speed-10.*dt)
	speed=maxf(MIN_SPEED,speed*exp(-TURN_DRAG*turn))
	var direction=velocity.normalized().slerp(offset.normalized(),turn/maxf(.00001,angle))
	a[1]=direction*speed

# The host reads live locks, guests read only the warning attached to a snapshot.
func warning(p):
	var nearest=INF
	var result={}
	for id in balls:
		var a=balls[id]
		var lock=a[11] if a.size()>11 else (a[3] if a.size()==4 else null)
		if !lock or !lock.key or lock.target!=p.uid:continue
		var distance=p.position.distance_squared_to(a[0])
		if distance<nearest:
			nearest=distance
			result={"id":id,"key":lock.key,"kind":kind_of(id)}
	return result

func deflect(uid,id,key):
	var a=balls.get(id)
	if !a or a.size()<=11 or !a[11] or !key or a[11].target!=uid or a[11].key!=key:return false
	a[11]=null
	var side=a[1].cross(Vector3.UP).normalized()
	a[1]=(side+Vector3.UP*.65).normalized()*a[1].length()
	a[2]=12.
	return true

func affect(p,k,power,owner,team,headshot=false):
	if p.hp<=0:
		return
	if k==2:
		if p.team==team:
			p.begin_recovery()
		return
	if p.team==team or p.effects.times.has("shield"):
		return
	if k==3:
		p.effects.apply("lemon",owner)
	if k==4:
		p.effects.apply("cold")
	if k==C.STONE:
		hit.emit(p,p.hp,owner,headshot)
		return
	var factor=multipliers[k]
	hit.emit(p,maxi(1,roundi(power*factor)),owner,headshot)

func fly(a,dt,space,team,targets,rewind=0,moving=false):
	a[6]-=dt
	if a[3]==C.SHARD and a[6]<lifetime-.58:
		a[1].x=0.
		a[1].z=0.
	var end=advance(a[0],a[1],a[2],dt)
	var r=contact(space,a[0],end,a[7],a[3],team,[] if a[5] in C.PODS or a[3]==C.SHARD else targets,rewind,moving)
	if r and r.collider is CharacterBody3D:
		var item=C.items[a[5]]
		if item.close_power>item.power:
			# Include the partial last tick. At 260 m/s one tick spans over 4 m.
			var distance=maxf(0.,lifetime-a[6]-dt)*item.speed+a[0].distance_to(r.position)
			a[8]=item.power_at(distance)
	a[0]=end
	a[1].y-=a[2]*dt
	return r

func blast(space,players,center,owner,team,radius,damage):
	for target in players.values():
		if target.hp<=0 or target.team==team:continue
		var closest=target.position
		closest.y=clampf(center.y,closest.y,target.eye().y)
		if closest.distance_squared_to(center)>radius*radius:continue
		if space.intersect_ray(PhysicsRayQueryParameters3D.create(center,chest(target),1)):continue
		affect(target,0,damage,owner,team)

func detonate(id,a,r,space,players,team):
	var point=r.position+r.normal*.045
	if a[3]==C.SMOKE:
		clouds[id]=[point,3.2]
		return
	if a[3]==C.SHARD:
		blast(space,players,point,a[4],team,1.15,12)
		return
	blast(space,players,point,a[4],team,BLAST_RADIUS,50)
	if a[3]!=C.FRAG:return
	# A short ballistic fan. Cap horizontal travel even when thrown off a roof.
	for i in 8:
		var side=Vector3.RIGHT.rotated(Vector3.UP,i*TAU/8.)
		var v=side*(2.4 if i%2 else 3.1)+Vector3.UP*(5.6 if i%2 else 5.)
		serial+=1
		balls[serial]=[point,v,20.,C.SHARD,a[4],7,lifetime,a[7].duplicate(),12,0,0]

func fits(space,p,at,ignored):
	if p.has_meta("front"):
		var level=p.get_meta("front")
		if level is Node and !level.within(at):return false
	var q=PhysicsShapeQueryParameters3D.new()
	q.shape=p.get_node("Hull").shape
	q.transform=Transform3D(Basis.IDENTITY,at+Vector3.UP*(q.shape.height*.5+.025))
	q.collision_mask=3
	q.exclude=ignored
	return space.intersect_shape(q,1).is_empty()

func warp_to(p,at):
	p.position=at
	p.velocity=Vector3.ZERO
	p.history.clear()
	p.motion.transit.active=-1
	p.motion.transit.flight=0
	p.motion.transit.gliding=false
	p.motion.ledge.frame=0
	p.motion.slide=0.
	p.motion.dash_ticks=0
	p.motion.grounded=false
	p.motion.grace=0.
	p.warp+=1

func transfer(space,p,r):
	if p.hp<=0:return
	var ignored=[p.get_rid()]
	if r.collider is CharacterBody3D:
		var other=r.collider
		ignored.append(other.get_rid())
		if !fits(space,p,other.position,ignored) or !fits(space,other,p.position,ignored):return
		var prior=p.position
		warp_to(p,other.position)
		warp_to(other,prior)
		return
	if r.normal.is_zero_approx():return
	# Leave room for the entire upright capsule on the near side of a wall.
	var hull=p.get_node("Hull").shape
	var offset=hull.radius+absf(r.normal.y)*(hull.height*.5-hull.radius)
	var at=r.position+r.normal*(offset+.065)-Vector3.UP*hull.height*.5
	if fits(space,p,at,ignored):
		warp_to(p,at)
	elif r.normal.y>=0.:
		at=r.position+r.normal*(hull.radius+.08)+Vector3.UP*.05
		if fits(space,p,at,ignored):warp_to(p,at)

func step(dt,space,players):
	field.step(dt,space,players,self)
	var targets=players.values()
	for p in targets:
		var h=p.history
		if !h.is_empty() and p.position.distance_squared_to(h.back()[0])>1.:h.clear()
		h.append([p.position,p.hull.height])
		if h.size()>MAX_REWIND+2:h.pop_front()
	for id in clouds.keys():
		clouds[id][1]-=dt
		if clouds[id][1]<=0:
			clouds.erase(id)
	for id in balls.keys():
		var a=balls[id]
		if a[6]<=dt or !players.has(a[4]):
			balls.erase(id)
			continue
		var team=players[a[4]].team
		if a.size()>11 and a[11]:guide(a,players,team,dt)
		# Catch up once, sweeping each missed tick against its own target poses.
		# From the next tick on, collisions always use the current world.
		var r={}
		for ago in range(a[9],-1,-1):
			r=fly(a,dt,space,team,targets,ago,true)
			if r:break
		a[9]=0
		if !r:continue
		balls.erase(id)
		var k=a[3]
		impact.emit(r.position,k,"hit" if r.collider is CharacterBody3D else ("glass" if r.collider.is_in_group("ice") else "snow"))
		if a[5] in C.PODS:
			var owner=players[a[4]]
			if owner.charges>0 and a[5] in owner.owned and field.place(id,a[5],owner,r,space):
				owner.charges-=1
			continue
		if a[5]==C.ROCKET and r.normal.y>.55:
			var shooter=players[a[4]]
			var delta=shooter.position-r.position
			if shooter.hp>0 and delta.length()<2.4 and delta.y>=-.2:
				shooter.motion.grounded=false
				shooter.motion.grace=0.
				shooter.velocity.y=maxf(shooter.velocity.y,16.)
				shooter.velocity+=Vector3(delta.x,0,delta.z).limit_length(1.)*7.
		if k in C.GRENADES or k==C.SHARD:
			if k!=C.SMOKE and r.collider.has_meta("timber"):
				r.collider.get_parent().damage(r.collider.get_meta("timber"),12 if k==C.SHARD else 50,players[a[4]])
			detonate(id,a,r,space,players,team)
			continue
		if k==C.TRANSFER:
			transfer(space,players[a[4]],r)
			continue
		if k==C.BOUNCE and a[12]>0 and !r.normal.is_zero_approx():
			a[12]-=1
			a[11]=null
			a[0]=r.position+r.normal*.035
			a[1]=a[1].bounce(r.normal.normalized())*.82
			balls[id]=a
		var power=a[8]
		if r.collider.has_meta("timber"):
			r.collider.get_parent().damage(r.collider.get_meta("timber"),power,players[a[4]])
			continue
		if r.collider.has_meta("placed"):
			field.damage(r.collider.get_meta("placed"),team,power)
			continue
		var object=r.collider.get_parent()
		if object and object.has_method("hit_snow") and object.level and object.section in object.level.allowed:
			object.hit_snow(power)
		if r.collider is CharacterBody3D:
			affect(r.collider,k,power,a[4],team,r.get("head",false))
		if a[5]==6:
			for p in players.values():
				var d=p.eye().distance_to(r.position)
				if p!=r.collider and d<3.6 and !space.intersect_ray(PhysicsRayQueryParameters3D.create(r.position+r.normal*0.06,p.eye(),1)):
					affect(p,k,roundi(power*(1-d/3.6)),a[4],team)

func projectile_slot(id):
	var a=balls[id]
	return a[5] if a.size()>=6 else 7

func kind_of(id):
	var a=balls[id]
	return a[1] if a.size()<=6 else a[3]

func snapshot():
	var out={}
	for id in balls:
		var a=balls[id]
		out[id]=[a[0],kind_of(id),a[1]]
		if a.size()>11 and a[11] and a[11].key:out[id].append({"target":a[11].target,"key":a[11].key})
		# Let the shooter reuse the predicted mesh for this exact release.
		if a[5] in C.SPECIAL_AMMO:
			out[id].append_array([a[4] if a[5] in C.PODS else null,a[10],a[5]])
		elif a[5]==7 and a[4]>1 and a[10]>0:out[id].append_array([a[4],a[10]])
	return out
