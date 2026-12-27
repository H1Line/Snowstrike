extends Node3D
const Kit=preload("res://Assets/kit.gd")
const C=preload("res://Inventory/catalog.gd")
var g
var camera=Camera3D.new()
const Pose=preload("res://Player/pose.gd")
var hero=Pose.new()
var hand=preload("res://Player/hands.gd").new()
var actors={}
var outline=ShaderMaterial.new()
const NAME_RANGE=24.
var visible_players={}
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
var ceremony=preload("res://Player/ceremony.gd").new()
var objectives=preload("res://Maps/objectives.gd").new()
var focus=0
var watching=0
var angles=Vector2.ZERO
var wire_outline=MeshInstance3D.new()
var wire_id=-1
var wire_grace=0

func highlight_wire():
	wire_outline.visible=false
	wire_grace=maxi(0,wire_grace-1)
	var p=g.players.get(g.net.local)
	if !p or p.hp<=0 or !g.ui.active or g.ui.radial or g.phase not in ["play","lobby"] or g.rules.prep>0 or g.rules.inter>0:
		wire_grace=0
		return
	var hit=p.motion.transit.aimed_wire(p,g.local_cmd[2],g.local_cmd[3])
	if !hit.is_empty():
		wire_grace=9
		wire_id=hit.id
	elif wire_grace>0:
		hit=p.motion.transit.aimed_wire(p,g.local_cmd[2],g.local_cmd[3],true)
		if hit.get("id",-1)!=wire_id:
			wire_grace=0
			return
	else:return
	var span=hit.wire[1]-hit.wire[0]
	wire_outline.global_transform=Transform3D(Basis(Quaternion(Vector3.UP,span.normalized())).scaled_local(Vector3(1,span.length(),1)),hit.wire[0]+span*.5)
	wire_outline.visible=true

func select_ally(direction=0):
	var local=g.players.get(g.net.local)
	if !local or local.hp>0 or g.phase not in ["play","lobby"]:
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
var guide_tick=-1
var guide_kind=-1
var scope_index=0
var aim=0.0
var zoom=1.0
var aim_progress=0.0

func trace_throw():
	var p=g.players.get(g.net.local)
	if g.phase in ["play","lobby"] and g.ui.active and p and p.hp>0 and C.throwable(p.slot) and p.wind_ticks>=p.WIND_MIN and p.refill<=0:
		if !guide.is_empty() and guide_kind==p.kind and g.tick-guide_tick<2:return
		guide_tick=g.tick
		guide_kind=p.kind
		guide=g.snow.preview(p,get_world_3d().direct_space_state)
	else:guide={}

func update_aim(p,dt):
	var allowed=g.ui.active and !g.ui.radial and p and p.hp>0 and p.slot!=C.ICICLE and !C.throwable(p.slot) and g.phase in ["play","lobby"]
	if !allowed:
		g.ui.aiming=false
		aim_progress=0.0
	else:
		var held=g.ui.aiming and p.refill<=0
		aim_progress=move_toward(aim_progress,1.0 if held else 0.0,dt*6.5)
	aim=smoothstep(0.,1.,aim_progress)
	zoom=lerpf(1.,float(C.ZOOMS[scope_index]),aim) if allowed and p.slot==C.SNIPER else 1.

func cycle_scope():
	var p=g.players.get(g.net.local)
	if !p or p.hp<=0 or p.slot!=C.SNIPER or g.ui.radial:return
	scope_index=(scope_index+1)%C.ZOOMS.size()
	g.audio.fx("detent")


func setup(game):
	g=game
	outline.shader=preload("res://Assets/player_ink.gdshader")
	# Only draw the far side of the sleeve. The original cable and scenery occlude it.
	var sleeve=CylinderMesh.new()
	sleeve.height=1.
	sleeve.top_radius=.105
	sleeve.bottom_radius=.105
	sleeve.radial_segments=16
	var white=StandardMaterial3D.new()
	white.shading_mode=BaseMaterial3D.SHADING_MODE_UNSHADED
	white.cull_mode=BaseMaterial3D.CULL_FRONT
	sleeve.material=white
	wire_outline.mesh=sleeve
	wire_outline.cast_shadow=GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	wire_outline.visible=false
	add_child(wire_outline)
	add_child(objectives)
	add_child(camera)
	add_child(ceremony)
	ceremony.setup(g)
	camera.near=.04
	camera.add_child(hand)
	add_child(hero)
	hero.setup(0)
	hero.position=Vector3(-3.38,.04,-2.1)
	hero.rotation.y=2.53
	g.feedback.connect(event)
	g.changed.connect(func():
		guide={}
		hand.obstruction=0.
		visible_players.clear()
		watching=0
		focus=0
		hand.identity="")

func event(d):
	if d[0]=="salvo":
		g.audio.fx("gear6",d[1],3)
		if g.settings.fx:
			fireworks(d[1],d[2])
			for offset in g.arena.level.supply.OFFSETS:burst(d[1]+offset,Color("ffbb52"),true)
	if d[0]=="hurt":
		if d[1]==g.net.local and d[2]!=d[1] and g.players.has(d[2]):
			hurt_time=.72
			var delta=g.players[d[2]].position-g.players[d[1]].position
			dmg_dir=atan2(delta.x,-delta.z)
		if d[2]==g.net.local and d[1]!=d[2]:
			hit_time=.16
	if d[0] in ["out","impact"]:
		burst(d[1],Color.WHITE if d[0]=="out" else C.color(d[2]),d[0]=="out" or d[2] in C.GRENADES)
		if d[0]=="impact" and d[2] in C.GRENADES:g.audio.fx("gear6",d[1],1)

	if d[0]=="out" and d.size()>6 and g.settings.fx:
		fireworks(d[1]+Vector3.UP*1.1,d[6])

func fireworks(origin,team):
	for i in [-1,0,1]:
		var color=Color("ffcc55") if i==0 else [Color("ff544c"),Color("49e6ff")][team]
		var rocket=burst(origin,color,true)
		rocket.amount=24
		rocket.lifetime=.64
		rocket.explosiveness=.05
		rocket.spread=12
		rocket.local_coords=false
		rocket.gravity=Vector3.DOWN*4
		rocket.initial_velocity_max=1.8
		rocket.restart()
		var apex=origin+Vector3(i*2.7,7-abs(i)*2,i)
		var tween=rocket.create_tween()
		tween.tween_property(rocket,"position",apex,.52).set_trans(Tween.TRANS_QUAD).set_ease(Tween.EASE_OUT)
		tween.tween_callback(func():
			var sparks=burst(apex,color,true)
			if !sparks:return
			sparks.amount=76
			sparks.spread=180
			sparks.lifetime=1.15
			sparks.initial_velocity_min=4.
			sparks.initial_velocity_max=7.
			sparks.gravity=Vector3.DOWN*8
			sparks.mesh.size=Vector3(.1,.18,.1)
			sparks.restart())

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
	return s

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
	for i in 22:
		var m=MeshInstance3D.new()
		m.mesh=mesh
		var radius=g.snow.BLAST_RADIUS
		var axis=Vector3(sin(i*2.4),0,cos(i*2.4))
		var dy=1.-(i+.5)/11.
		m.position=(axis*sqrt(1.-dy*dy)+Vector3.UP*dy)*radius*.5 if i else Vector3.ZERO
		m.scale*=radius if i else radius*1.6
		node.add_child(m)
	return node

func prune(nodes,active):
	for id in nodes.keys():
		if !active.has(id):
			nodes[id].queue_free()
			nodes.erase(id)

func rendered_position(p):
	if p.uid!=g.net.local and !p.remote_snapshots.is_empty():return p.remote_render_position
	return p.position+p.smooth+p.remote_lead

func rendered_velocity(p):
	if p.uid!=g.net.local and !p.remote_snapshots.is_empty():return p.remote_render_velocity
	return p.velocity

# Ray tests belong to the physics tick. Project the interpolated position again
# when drawing so tags follow the visible model between server snapshots.
func track_names():
	if g.ui.active and !ceremony.flying and g.tick%2==1:return
	visible_players.clear()
	if ceremony.flying:return
	var viewer=g.players.get(focus)
	if !g.ui.active or !viewer or viewer.hp<=0:return
	var origin=camera.global_position
	var space=get_world_3d().direct_space_state
	hand.obstruction=0.
	if viewer.slot!=7 and !C.throwable(viewer.slot):
		var query=PhysicsRayQueryParameters3D.create(origin,origin-camera.global_basis.z*.94,1)
		var hit=space.intersect_ray(query)
		if hit:hand.obstruction=1.-smoothstep(.24,.94,origin.distance_to(hit.position))
	for p in g.players.values():
		if p==viewer or p.hp<=0:continue
		var feet=rendered_position(p)
		var head=feet+Vector3.UP*(p.get_node("Hull").shape.height-.23)
		var distance_sq=origin.distance_squared_to(head)
		if distance_sq>NAME_RANGE*NAME_RANGE and p.team!=viewer.team:continue
		if !camera.is_position_in_frustum(head):continue
		if g.snow.obscured(origin,head):continue
		var query=PhysicsRayQueryParameters3D.create(origin,head,3,[viewer.get_rid(),p.get_rid()])
		query.hit_from_inside=true
		if space.intersect_ray(query).is_empty():visible_players[p.uid]=distance_sq

func advance_remote(p,dt):
	if p.uid==g.net.local or p.remote_snapshots.is_empty():return
	var local=g.players.get(g.net.local)
	var ping=float(local.ping) if local else float(p.ping)
	var delay=clampf(ceilf(ping*.03+3.0),4.0,14.0)
	var latest=float(p.remote_snapshots.back()[0])
	var playback_limit=latest-delay
	if p.remote_render_tick<0.0:p.remote_render_tick=playback_limit
	if p.remote_render_tick<playback_limit:
		p.remote_render_tick=minf(playback_limit,p.remote_render_tick+dt*60.0*1.12)
	var frames=p.remote_snapshots
	while frames.size()>2 and frames[1][0]<=p.remote_render_tick:frames.pop_front()
	if p.remote_render_tick<=frames[0][0]:
		p.remote_render_position=frames[0][1]
		p.remote_render_yaw=frames[0][2]
		p.remote_render_pitch=frames[0][3]
		p.remote_render_velocity=frames[0][4]
		return
	for i in range(frames.size()-1):
		var a=frames[i]
		var b=frames[i+1]
		if p.remote_render_tick<=b[0]:
			var weight=clampf((p.remote_render_tick-a[0])/maxf(1.0,b[0]-a[0]),0.0,1.0)
			p.remote_render_position=a[1].lerp(b[1],weight)
			p.remote_render_yaw=lerp_angle(a[2],b[2],weight)
			p.remote_render_pitch=lerpf(a[3],b[3],weight)
			p.remote_render_velocity=a[4].lerp(b[4],weight)
			return
	var last=frames.back()
	p.remote_render_position=last[1]
	p.remote_render_yaw=last[2]
	p.remote_render_pitch=last[3]
	p.remote_render_velocity=last[4]

var created_this_frame=0
func display(p,dt):
	var id=p.uid
	if !actors.has(id):
		if id!=focus and ceremony.flying and g.rules.prep>.65:
			if created_this_frame>=1:return
			created_this_frame+=1
		var n=Node3D.new()
		add_child(n)
		actors[id]=n
		n.set_meta("shots",p.shots)
		n.set_meta("actions",preload("res://Audio/mixer.gd").Actions.new())
		n.set_meta("status",[])
		n.set_meta("feet",preload("res://Audio/mixer.gd").Footfalls.new())
	var node=actors[id]
	var self_view=focus==id
	var fired=p.shots>node.get_meta("shots")
	var air=!p.motion.grounded
	var sound=node.get_meta("feet").sample(p,dt)
	var launched=g.audio and node.get_meta("actions").sample(g.audio,p,self_view,rendered_position(p))
	if g.audio and p.hp>0:
		if fired and p.slot==C.ICICLE:g.audio.fx("dash",p.eye(),-4)
		elif fired:g.audio.fx("gear"+str(0 if p.slot==C.GUIDED else (6 if p.slot==C.ROCKET else (7 if p.slot in C.PODS else p.slot))),p.eye())
		if sound!="" and !launched:g.audio.fx(sound,p.position,-7 if sound in ["ice","step"] else -4)
		for st in p.effects.times:
			if st!="shield" and !node.get_meta("status").has(st):g.audio.fx(st,p.position)
	node.set_meta("status",p.effects.times.keys())
	node.set_meta("shots",p.shots)
	node.visible=!self_view
	if self_view:
		if node.get_meta("last_kind",p.kind)!=p.kind:g.audio.fx("kind"+str([0,1,2,3,4,5,4,3,1,3,5][p.kind]))
		node.set_meta("last_kind",p.kind)
		hand.update(p,dt,timer,fired,g.settings.bob,angles,aim)
		return
	var asset=("frozen" if g.rules.mode==2 else "snowman") if p.hp<=0 else "skater"+str(p.team)
	var changed_asset=node.get_meta("asset","")!=asset
	if changed_asset:
		for o in node.get_children():
			node.remove_child(o)
			o.queue_free()
		if p.hp>0:
			var figure=Pose.new()
			node.add_child(figure)
			figure.setup(p.team)
			for mesh in figure.meshes.values():mesh.material_overlay=outline
		else:Kit.model(asset,node)
		node.set_meta("asset",asset)
		node.rotation.y=p.yaw
	if p.hp>0 and p.motion.transit.gliding and !node.has_node("Glider"):
		var wing=preload("res://Player/glider.gd").new(p.team)
		wing.name="Glider"
		node.add_child(wing)
	if node.has_node("Glider"):
		var wing=node.get_node("Glider")
		wing.visible=p.motion.transit.gliding
		wing.scale=Vector3.ONE*clampf(1.-p.velocity.y/44.,.01,1.)
		wing.rotation.z=lerpf(wing.rotation.z,-p.velocity.rotated(Vector3.UP,-p.yaw).x*.013,dt*6.)
	node.position=rendered_position(p)
	var shown_yaw=p.remote_render_yaw if p.uid!=g.net.local and !p.remote_snapshots.is_empty() else p.yaw
	var shown_pitch=p.remote_render_pitch if p.uid!=g.net.local and !p.remote_snapshots.is_empty() else p.pitch
	var shown_velocity=rendered_velocity(p)
	node.rotation.y=lerp_angle(node.rotation.y,shown_yaw,1-exp(-dt*22))
	if p.hp>0:
		# Keep transforms and shot events current. Distant and off-camera skeletons
		# can advance less frequently without slowing their animation clocks.
		var age=node.get_meta("pose_age",0.)+dt
		var distance=camera.position.distance_squared_to(node.position)
		var interval=.075 if distance>8100. else (.04 if distance>2025. else 0.)
		if distance>16. and !camera.is_position_in_frustum(node.position+Vector3.UP):interval=.12
		if !changed_asset and !fired and age<interval:
			node.set_meta("pose_age",age)
			return
		node.set_meta("pose_age",0.)
		node.get_child(0).pose(age,timer+id%10,p.slot,p.kind,shown_velocity.rotated(Vector3.UP,-node.rotation.y),p.motion.duck,p.motion.slide>0,air,shown_pitch,fired,p.refill>0,false,p.draw_amount(),p.motion.ledge.pose(),p.motion.transit.active>=0,p.motion.dash_ticks>0,p.hp)

func update(dt):
	if g.phase=="play" and g.rules.mode==g.rules.MEGA:
		g.arena.level.supply.art.update(g)
		g.arena.level.loot.display(timer)
	objectives.update(g)
	timer+=dt
	for remote in g.players.values():advance_remote(remote,dt)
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
		hero.visible=g.ui.screen not in g.ui.front.EQUIPMENT
		hero.setup(maxi(0,g.settings.team))
		camera.fov=57
		camera.position=Vector3(-3.38,1.1,1.12)
		camera.look_at(Vector3(-3.38,.88,-2.1))
		hero.rotation.y=2.953+sin(timer*.58)*.095
		if hero.visible:hero.pose(dt,timer,7,0,Vector3.ZERO,false,false,false,.0,false,false,true)
	elif g.phase=="joining" or !p:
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
		var shown_position=rendered_position(p)
		var shown_velocity=rendered_velocity(p)
		var fast=Vector2(shown_velocity.x,shown_velocity.z).length()
		var fx=g.settings.fx
		var bob=g.settings.bob
		step+=fast*dt*1.52
		var bump=sin(step)*minf(fast/8,1)*.037 if bob and p.motion.grounded else 0.0
		height=lerpf(height,.98 if p.motion.duck else 1.57,1-exp(-dt*17))
		var dy=shown_position.y-previous_y
		if p.motion.grounded and absf(dy)>.115 and absf(dy)<.52 and !p.motion.landed:
			stairs=clampf(stairs-dy,-.4,.4)
		previous_y=shown_position.y
		stairs=lerpf(stairs,0.,1-exp(-dt*17))
		camera.position=shown_position+Vector3.UP*(height+bump*(1.-aim)+stairs)
		camera.rotation=Vector3(angles.y,angles.x,.057 if fx and p.motion.slide>0 else 0.0)
		var target_fov=rad_to_deg(2.*atan(tan(deg_to_rad(g.settings.fov)*.5)/zoom))
		if fx and p.hp>0:
			var boost=clampf((fast-7.)*.2,0.,1.2)
			if p.motion.slide>0:boost=2.5
			boost=maxf(boost,4.*minf(1.,p.motion.dash_ticks/6.))
			target_fov+=boost*(1.-aim)
		camera.fov=lerpf(camera.fov,target_fov,1-exp(-dt*(30 if aim>0.0 else 12)))
		if p.hp<=0:
			camera.position.y=p.position.y+2.35
			camera.rotation.x=-.24
		hand.visible=p.hp>0
	ceremony.update(dt,camera)
	created_this_frame=0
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
			var slot=g.snow.projectile_slot(id)
			var model=C.items[slot].model if slot in C.PODS else ("front/jet" if slot==C.ROCKET else "orb"+str(k))
			balls[id]=Kit.model(model,self,a[0])
			var mat=StandardMaterial3D.new()
			mat.shading_mode=BaseMaterial3D.SHADING_MODE_UNSHADED
			mat.albedo_color=Color("ffaf48") if slot==C.ROCKET else C.color(k)
			var trail=MeshInstance3D.new()
			trail.mesh=BoxMesh.new()
			trail.mesh.size=Vector3(.085,.085,1.05) if slot==C.ROCKET else Vector3(.059,.059,.36)
			trail.mesh.material=mat
			trail.position.z=.61 if slot==C.ROCKET else .19
			balls[id].add_child(trail)
		var orb=balls[id]
		var point=a[0]
		if !g.net.server and !g.predicted.balls.has(-id):
			point+=a[2]*sample_age
			# At handoff a confirmed throw can trail its local preview by one trip.
			# Ease back onto the authoritative path without reversing the flight.
			if id<0:
				var dir=a[2].normalized()
				var gap=(orb.position-point).dot(dir)
				if gap>0.:point+=dir*gap
		var delta=point-orb.position
		if delta.length_squared()>.0001 and absf(delta.normalized().y)<.998:orb.look_at(point)
		orb.position=point
		orb.scale=Vector3.ONE*(.45 if k==C.SHARD else 1.)*clampf(camera.position.distance_to(orb.position)*.062,1.0,1.8)
	prune(clouds,g.snow.clouds)
	for id in g.snow.clouds:
		var a=g.snow.clouds[id]
		if !clouds.has(id):clouds[id]=puff(a[0])
		clouds[id].scale=Vector3.ONE*clampf(a[1]*2,.01,1)
		clouds[id].rotation.y+=dt*.32
	if g.arena.flakes:
		if g.arena.index==5:g.arena.level.weather(camera.global_position,g.arena.flakes)
		g.arena.flakes.visible=g.settings.fx
		if g.arena.level:g.arena.flakes.global_position=camera.global_position+Vector3.UP*7
