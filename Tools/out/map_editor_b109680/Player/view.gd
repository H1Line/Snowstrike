extends Node3D
const Kit=preload("res://Assets/kit.gd")
const C=preload("res://Inventory/catalog.gd")
var g
var camera=Camera3D.new()
const Pose=preload("res://Player/pose.gd")
var hero=Pose.new()
var hand=preload("res://Player/hands.gd").new()
var actors={}
var balls={}
var clouds={}
var timer=0.0
var step=0.0
var height=1.57
var previous_y=0.0
var stairs=0.0
var snapshot_tick=-1
var sample_age=0.0
var hit_time=0.0
var hurt_time=0.0
var dmg_dir=0.0
var objectives=preload("res://Maps/objectives.gd").new()
var focus=0
var watching=0
var angles=Vector2.ZERO

func select_ally(direction=0):
	var local=g.players.get(g.net.local)
	if !local or local.hp>0 or g.phase!="play":
		watching=0
		return
	var current=g.players.get(watching)
	if direction==0 and current and current.team==local.team and current.hp>0:return
	var allies=[]
	for other in g.players.values():
		if other.team==local.team and other.hp>0:allies.append(other.uid)
	allies.sort()
	var index=allies.find(watching)
	watching=0 if allies.is_empty() else allies[posmod(index+direction,allies.size()) if index>=0 else 0]
var guide={}
var aim=0.0
var zoom=1.0
var aim_progress=0.0

func trace_throw():
	var p=g.players.get(g.net.local)
	if g.phase=="play" and g.ui.active and p and p.hp>0 and p.slot==7 and p.wind_ticks>=p.WIND_MIN and !p.released and p.refill<=0 and (g.net.server or (g.local_cmd[4]&16)):
		guide=g.snow.preview(p,get_world_3d().direct_space_state)
	else:guide={}

func update_aim(p,dt):
	var allowed=g.ui.active and !g.ui.radial and p and p.hp>0 and p.slot!=7 and g.phase=="play"
	if !allowed:
		g.ui.aiming=false
		aim_progress=0.0
	else:
		var held=g.ui.aiming and p.refill<=0
		aim_progress=move_toward(aim_progress,1.0 if held else 0.0,dt*6.5)
	aim=smoothstep(0.,1.,aim_progress)
	zoom=lerpf(1.0,2.1 if allowed and p.slot==4 else 1.48,aim)


func setup(game):
	g=game
	add_child(objectives)
	add_child(camera)
	camera.near=.04
	camera.add_child(hand)
	add_child(hero)
	hero.setup(0)
	hero.position=Vector3(-2.28,.04,-2.1)
	hero.rotation.y=2.53
	g.feedback.connect(event)
	g.changed.connect(func():
		guide={}
		watching=0
		focus=0
		hand.identity="")

func event(d):
	if d[0]=="gather":
		burst(d[1]+Vector3.UP*.54,Color.WHITE,false)
		g.audio.fx("snow",d[1])
	if d[0]=="hurt":
		if d[1]==g.net.local:
			hurt_time=.46
			if g.players.has(d[2]):
				var delta=g.players[d[2]].position-camera.position
				dmg_dir=atan2(delta.x,-delta.z)+camera.rotation.y
		if d[2]==g.net.local and d[1]!=d[2]:
			hit_time=.16
			g.audio.fx("confirm",null,-3)
	if d[0] in ["out","impact"]:
		burst(d[1],Color.WHITE if d[0]=="out" else C.color(d[2]),d[0]=="out")

func burst(pos,col,big):
	if !g.settings.fx:return
	var near_factor=clampf(camera.global_position.distance_to(pos)/1.8,.22,1.)
	var s=CPUParticles3D.new()
	s.mesh=BoxMesh.new()
	s.mesh.size=Vector3.ONE*(.105 if big else .055)*near_factor
	var mat=StandardMaterial3D.new()
	mat.albedo_color=col
	mat.shading_mode=BaseMaterial3D.SHADING_MODE_UNSHADED
	s.mesh.material=mat
	s.amount=roundi((37 if big else 18)*sqrt(near_factor))
	s.lifetime=(.68 if big else .33)*sqrt(near_factor)
	s.explosiveness=.98
	s.spread=115
	s.gravity=Vector3.DOWN*12
	s.scale_amount_min=.46
	s.scale_amount_max=1.22
	s.direction=Vector3.UP
	s.initial_velocity_min=1.5*near_factor
	s.initial_velocity_max=(6.9 if big else 3.8)*near_factor
	s.one_shot=true
	s.position=pos
	add_child(s)
	s.finished.connect(s.queue_free)

func puff(pos):
	var node=Node3D.new()
	add_child(node)
	node.position=pos
	var mat=StandardMaterial3D.new()
	mat.transparency=BaseMaterial3D.TRANSPARENCY_ALPHA
	mat.albedo_color=Color(.87,.9,1,.43)
	mat.cull_mode=BaseMaterial3D.CULL_DISABLED
	mat.shading_mode=BaseMaterial3D.SHADING_MODE_UNSHADED
	var mesh=SphereMesh.new()
	mesh.radial_segments=9
	mesh.rings=5
	mesh.material=mat
	for i in 15:
		var m=MeshInstance3D.new()
		m.mesh=mesh
		m.position=Vector3(randf_range(-1.65,1.65),randf_range(-.25,1.9),randf_range(-1.65,1.65))
		m.scale*=randf_range(1.7,3.8)
		node.add_child(m)
	return node

func prune(nodes,active):
	for id in nodes.keys():
		if !active.has(id):
			nodes[id].queue_free()
			nodes.erase(id)

func display(p,dt):
	var id=p.uid
	if !actors.has(id):
		var n=Node3D.new()
		add_child(n)
		actors[id]=n
		n.set_meta("shots",p.shots)
		n.set_meta("refill",false)
		n.set_meta("status",[])
		n.set_meta("air",false)
		n.set_meta("step",0.0)
	var node=actors[id]
	var self_view=focus==id
	var fired=p.shots!=node.get_meta("shots")
	var filled=p.refill>0 and !node.get_meta("refill")
	var air=!p.motion.grounded
	var running=p.velocity.length()
	if g.audio and p.hp>0:
		if fired:g.audio.fx("gear"+str(p.slot),p.eye())
		if filled:g.audio.fx("fill",p.eye())
		if node.get_meta("air")!=air and (p.velocity.y>1 or !air):
			g.audio.fx("jump" if air else "land",p.position)
		for st in p.effects.times:
			if st!="shield" and !node.get_meta("status").has(st):g.audio.fx(st,p.position)
		if !air and running>1.0:
			var dist=node.get_meta("step")+running*dt
			if dist>2.65:
				dist=0
				g.audio.fx("slide" if p.motion.slide>0 else ("ice" if p.motion.ice else "step"),p.position,-7)
			node.set_meta("step",dist)
	node.set_meta("refill",p.refill>0)
	node.set_meta("status",p.effects.times.keys())
	node.set_meta("air",air)
	node.set_meta("shots",p.shots)
	node.visible=!self_view
	if self_view:
		if node.get_meta("last_kind",p.kind)!=p.kind:g.audio.fx("kind"+str(p.kind))
		node.set_meta("last_kind",p.kind)
		hand.update(p,dt,timer,fired,g.settings.bob,angles,aim)
		return
	var asset=("frozen" if g.rules.mode==2 else "snowman") if p.hp<=0 else "skater"+str(p.team)
	if node.get_meta("asset","")!=asset:
		for o in node.get_children():
			node.remove_child(o)
			o.queue_free()
		if p.hp>0:
			var figure=Pose.new()
			node.add_child(figure)
			figure.setup(p.team)
		else:Kit.model(asset,node)
		node.set_meta("asset",asset)
		node.rotation.y=p.yaw
	node.position=p.position+p.smooth
	node.rotation.y=lerp_angle(node.rotation.y,p.yaw,1-exp(-dt*17))
	if p.hp>0:
		node.get_child(0).pose(dt,timer+id%10,p.slot,p.kind,p.velocity.rotated(Vector3.UP,-node.rotation.y),p.motion.duck,p.motion.slide>0,air,p.pitch,fired,p.refill>0,false,p.draw_amount())

func update(dt):
	objectives.update(g)
	if g.phase=="play":g.loot.draw()
	timer+=dt
	hurt_time=maxf(0,hurt_time-dt)
	hit_time=maxf(0,hit_time-dt)
	var p=g.players.get(g.net.local)
	update_aim(p,dt)
	select_ally()
	if watching!=0:p=g.players[watching]
	var prior_focus=focus
	hero.visible=g.phase=="menu"
	hand.visible=false
	focus=0
	if hero.visible:
		hero.setup(maxi(0,g.settings.team))
		camera.fov=50
		camera.position=Vector3(-3.38,1.10,.84)
		camera.look_at(Vector3(-3.38,.93,-2.1))
		hero.rotation.y=2.953+sin(timer*.58)*.095
		hero.pose(dt,timer,7,0,Vector3.ZERO,false,false,false,.0,false,false,true)
	elif g.phase in ["lobby","joining"] or !p:
		camera.fov=70
		camera.position=Vector3(-18,10,16)
		camera.look_at(Vector3(0,1,0))
	elif p:
		focus=p.uid
		var desired=Vector2(p.yaw,p.pitch) if watching!=0 else Vector2(g.local_cmd[2],g.local_cmd[3])
		if focus!=prior_focus:
			angles=desired
			previous_y=p.position.y
			height=.98 if p.motion.duck else 1.57
			stairs=0.
			step=0.
			hand.identity=""
			hand.arc.advance(1.,0.,false)
			if watching!=0:
				hurt_time=0.
				hit_time=0.
		elif watching!=0:
			var weight=1.-exp(-dt*24.)
			angles.x=lerp_angle(angles.x,desired.x,weight)
			angles.y=lerpf(angles.y,desired.y,weight)
		else:angles=desired
		var fast=Vector2(p.velocity.x,p.velocity.z).length()
		var fx=g.settings.fx
		var bob=g.settings.bob
		step+=fast*dt*1.52
		var bump=sin(step)*minf(fast/8,1)*.037 if bob and p.motion.grounded else 0.0
		height=lerpf(height,.98 if p.motion.duck else 1.57,1-exp(-dt*17))
		var dy=p.position.y-previous_y
		if p.motion.grounded and absf(dy)>.115 and absf(dy)<.52 and !p.motion.landed:
			stairs=clampf(stairs-dy,-.4,.4)
		previous_y=p.position.y
		stairs=lerpf(stairs,0.,1-exp(-dt*17))
		camera.position=p.position+p.smooth+Vector3.UP*(height+bump*(1.-aim)+stairs)
		camera.rotation=Vector3(angles.y,angles.x,.057 if fx and p.motion.slide>0 else 0.0)
		var target_fov=rad_to_deg(2.*atan(tan(deg_to_rad(g.settings.fov)*.5)/zoom))
		if fx:target_fov+=clampf(fast-7,0,10)*(1.-aim)
		camera.fov=lerpf(camera.fov,target_fov,1-exp(-dt*(30 if aim>0.0 else 12)))
		if p.hp<=0:
			camera.position.y=p.position.y+2.35
			camera.rotation.x=-.24
		hand.visible=p.hp>0
	prune(actors,g.players)
	for other in g.players.values():display(other,dt)
	if snapshot_tick!=g.last_packet:
		snapshot_tick=g.last_packet
		sample_age=0.0
	else:sample_age=minf(.05,sample_age+dt)
	prune(balls,g.snow.balls)
	for id in g.snow.balls:
		var a=g.snow.balls[id]
		var k=g.snow.kind_of(id)
		if !balls.has(id):
			balls[id]=Kit.model("orb"+str(k),self,a[0])
			var mat=StandardMaterial3D.new()
			mat.shading_mode=BaseMaterial3D.SHADING_MODE_UNSHADED
			mat.albedo_color=C.color(k)
			var trail=MeshInstance3D.new()
			trail.mesh=BoxMesh.new()
			trail.mesh.size=Vector3(.059,.059,.36)
			trail.mesh.material=mat
			trail.position.z=.19
			balls[id].add_child(trail)
		var orb=balls[id]
		var point=a[0] if g.net.server or a.size()<3 else a[0]+a[2]*sample_age
		var delta=point-orb.position
		if delta.length_squared()>.0001 and absf(delta.normalized().y)<.998:orb.look_at(point)
		orb.position=point
		orb.scale=Vector3.ONE*clampf(camera.position.distance_to(orb.position)*.062,1.0,1.8)
	prune(clouds,g.snow.clouds)
	for id in g.snow.clouds:
		var a=g.snow.clouds[id]
		if !clouds.has(id):clouds[id]=puff(a[0])
		clouds[id].scale=Vector3.ONE*clampf(a[1]*2,.01,1)
		clouds[id].rotation.y+=dt*.32
	if g.arena.flakes:g.arena.flakes.visible=g.settings.fx
