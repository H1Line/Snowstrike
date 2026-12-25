extends RefCounted
# Only the host places, fires and heals. Clients reconstruct solid cover from snapshots.
const C=preload("res://Inventory/catalog.gd")
const Kit=preload("res://Assets/kit.gd")
const RANGE=25.
const LIFE=15.
const HEALTH=100
var units={}

func clear():
	for id in units.keys():remove(id)

func remove(id):
	var u=units[id]
	if is_instance_valid(u.body):u.body.free()
	units.erase(id)

func shape(body,form,at,angle=0.):
	var node=CollisionShape3D.new()
	node.shape=form
	node.position=at
	node.rotation.y=angle
	body.add_child(node)

func cylinder(body,r,h,y):
	var form=CylinderShape3D.new()
	form.radius=r
	form.height=h
	shape(body,form,Vector3.UP*y)

func build(parent,id,slot,owner,team,point,yaw):
	var body=StaticBody3D.new()
	body.position=point
	body.set_meta("placed",id)
	var fort=slot==C.FORT
	var head
	if fort:
		body.rotation.y=yaw
		var wall=BoxShape3D.new()
		wall.size=Vector3(.79,2.01,.31)
		for i in 14:
			var a=.48+(TAU-.96)*(i+.5)/14.
			shape(body,wall,Vector3(sin(a)*1.92,1.,cos(a)*1.92),a)
		cylinder(body,1.88,.41,2.205)
		cylinder(body,1.47,.34,2.55)
		cylinder(body,.91,.22,2.83)
	else:
		cylinder(body,.39,.39,.195)
		cylinder(body,.32,.63,.695)
	parent.add_child(body)
	if DisplayServer.get_name()!="headless":
		Kit.model("front/igloo" if fort else "front/sentry_base",body)
		if !fort:
			head=Kit.model("front/sentry_head",body)
			head.rotation.y=yaw
			var bar=Label3D.new()
			bar.name="Health"
			bar.position.y=1.3
			bar.billboard=BaseMaterial3D.BILLBOARD_ENABLED
			bar.pixel_size=.005
			bar.font_size=28
			bar.visibility_range_end=22
			body.add_child(bar)
			bar.modulate=Color("ff8563") if team==0 else Color("85dbff")
			bar.text=str(HEALTH)
	units[id]={"body":body,"head":head,"slot":slot,"uid":owner,"team":team,"yaw":yaw,"hp":HEALTH,"life":LIFE,"cool":.45}

func place(id,slot,owner,r,space)->bool:
	if slot==C.TURRET:
		var count=0
		for u in units.values():
			if u.slot!=C.TURRET:continue
			if u.uid==owner.uid:return false
			if u.team==owner.team:count+=1
		if count>=3:return false
	if r.normal.y<.94 or r.collider.has_meta("placed") or !(r.collider is StaticBody3D):return false
	var fort=slot==C.FORT
	var radius=2.16 if fort else .48
	var point=r.position
	# Support the full footprint. Reject roof edges, low ceilings and intersecting walls.
	for i in 8:
		var at=point+Vector3.RIGHT.rotated(Vector3.UP,i*TAU/8.)*radius
		var floor_hit=space.intersect_ray(PhysicsRayQueryParameters3D.create(at+Vector3.UP*.18,at-Vector3.UP*.21,1))
		if !floor_hit or floor_hit.normal.y<.94 or floor_hit.collider.has_meta("placed"):return false
	var probe=PhysicsShapeQueryParameters3D.new()
	var volume=CylinderShape3D.new()
	volume.radius=radius
	volume.height=2.8 if fort else .88
	probe.shape=volume
	probe.transform.origin=point+Vector3.UP*(.16+volume.height*.5)
	probe.collision_mask=3
	for hit in space.intersect_shape(probe):
		if fort and hit.collider is CharacterBody3D and hit.collider.position.distance_to(point)<1.25:continue
		return false
	var back=owner.position-point
	var yaw=atan2(back.x,back.z) if back.length_squared()>.001 else owner.yaw
	build(owner.get_parent(),id,slot,owner.uid,owner.team,point,yaw)
	return true

func damage(id,team,amount):
	var u=units.get(id)
	if !u or u.slot!=C.TURRET or team==u.team:return
	u.hp-=amount
	if u.head:u.body.get_node("Health").text=str(maxi(0,u.hp))
	if u.hp<=0:remove(id)

func step(dt,space,players,snow):
	for id in units.keys():
		var u=units[id]
		var point=u.body.position
		u.life-=dt
		if u.life<=0 or !players.has(u.uid) or players[u.uid].team!=u.team:
			remove(id)
			continue
		u.cool-=dt
		if u.slot==C.FORT:
			if u.cool>0:continue
			u.cool=.5
			for p in players.values():
				if p.hp<=0 or p.team!=u.team:continue
				var d=p.position-point
				if d.y>=-.2 and d.y<1.6 and d.x*d.x+d.z*d.z<2.8:
					p.hp=mini(100,p.hp+5)
			continue
		if u.cool>0:continue
		u.cool=.15
		var origin=point+Vector3.UP*.74
		var closest=RANGE
		var aim=Vector3.ZERO
		for p in players.values():
			if p.hp<=0 or p.team==u.team or p.effects.times.has("shield"):continue
			var goal=snow.chest(p)
			var dist=origin.distance_to(goal)
			if dist>=closest or snow.obscured(origin,goal):continue
			if space.intersect_ray(PhysicsRayQueryParameters3D.create(origin,goal,1,[u.body.get_rid()])):continue
			closest=dist
			aim=goal-origin
		if aim.is_zero_approx():continue
		u.cool=.25
		u.yaw=atan2(-aim.x,-aim.z)
		if u.head:u.head.rotation.y=u.yaw
		snow.serial+=1
		snow.balls[snow.serial]=[origin,aim.normalized()*300.,0.,0,u.uid,7,snow.lifetime,[u.body.get_rid()],4,0,0]

func pack():
	var out={}
	for id in units:
		var u=units[id]
		out[id]=[u.slot,u.uid,u.team,u.body.position,u.yaw,u.hp]
	return out

func read(parent,data):
	for id in units.keys():
		if !data.has(id):remove(id)
	for id in data:
		var a=data[id]
		if !units.has(id):build(parent,id,a[0],a[1],a[2],a[3],a[4])
		var u=units[id]
		if u.head and u.hp!=a[5]:u.body.get_node("Health").text=str(a[5])
		u.hp=a[5]
		u.yaw=a[4]
		if u.head:u.head.rotation.y=u.yaw
