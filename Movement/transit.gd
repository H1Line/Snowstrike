extends RefCounted
# Test devices stay inside their sector. Both endpoints can be used.
const cables=[[Vector3(-59,0,-24.5),Vector3(-28,0,-24.5)],[Vector3(-9,0,22.5),Vector3(18,0,22.5)],[Vector3(32,0,-21.5),Vector3(59,0,-21.5)]]
const pads=[Vector3(-51,0,-3),Vector3(-4,.04,-1),Vector3(34,0,-1.5)]
const height=3.4
const speed=15.
const lift=14.
var level
var active=-1
var target=0
var cooldown=0.
var ride_delay=0.
var use_ticks=0
var release_required=false
enum Ride { BOARD, CROSS, LOWER, LIFT }
var stage=Ride.CROSS
var flight=0
var gliding=false
var last_pad=-1
const GRAB=512
var mount_fraction=0.

# Both the reticle and the authoritative simulation test the visible segment.
func aimed_wire(body,yaw,pitch,grabbing=false):
	if active>=0 or ride_delay>0 or !body.has_meta("front"):return {}
	var map=body.get_meta("front")
	if !(map is Node) or map.legacy:return {}
	var eye=body.eye()
	var look=Vector3.FORWARD.rotated(Vector3.RIGHT,pitch).rotated(Vector3.UP,yaw)
	var best={}
	var best_error=INF
	for i in map.lines.size():
		var line=map.lines[i]
		if !line.enabled or line.section not in map.allowed or (line.grounded_only and !body.motion.grounded):continue
		var wire=line.cable()
		if wire.is_empty():continue
		var span=wire[1]-wire[0]
		if span.length_squared()<.01:continue
		var closest=Geometry3D.get_closest_points_between_segments(eye,eye+look*line.grab_range,wire[0],wire[1])
		var distance=eye.distance_to(closest[1])
		if distance>line.grab_range or (closest[1]-eye).dot(look)<=0.:continue
		# Allow for travel between seeing the outline and pressing F at speed.
		var margin=.2+distance*.034
		if grabbing:margin+=clampf(body.velocity.length()*.13,.12,1.15)
		var error=closest[0].distance_to(closest[1])/margin
		if error>=best_error or error>1.:continue
		var ray=PhysicsRayQueryParameters3D.create(eye,closest[1],1,[body.get_rid()])
		if !body.get_world_3d().direct_space_state.intersect_ray(ray).is_empty():continue
		var t=clampf((eye-wire[0]).dot(span)/span.length_squared(),0.,1.)
		var ends=line.points()
		var mount=ends[0].lerp(ends[1],t)+Vector3.UP*line.height
		var travel=mount-body.global_position
		var lift=body.test_move(body.global_transform,travel)
		if lift:
			# Clear low crates or roof edges without clipping through a wall.
			var up=Vector3.UP*travel.y
			if travel.y<=0. or body.test_move(body.global_transform,up):continue
			if body.test_move(body.global_transform.translated(up),travel-up):continue
		var forward=look.dot(span.normalized())
		var dest=1 if t<.5 else 0
		if minf(t,1.-t)*span.length()>line.radius:
			var along=body.velocity.dot(span.normalized())
			if absf(forward)>.08:dest=1 if forward>0 else 0
			elif absf(along)>1.:dest=1 if along>0 else 0
		if !line.both_ways:
			if (1.-t)*span.length()<line.radius:continue
			dest=1
		best={"id":i,"wire":wire,"fraction":t,"dest":dest,"lift":lift}
		best_error=error
	return best

static func build(a):
	if !a.visual:return
	for line in cables:
		for at in line:
			a.Kit.model("front/post",a,at,PI*.5,1.14)
		var prev=line[0]+Vector3.UP*5.45
		for i in range(1,13):
			var t=i/12.
			var at=line[0].lerp(line[1],t)+Vector3.UP*(5.45-1.6*t*(1.-t))
			var piece=a.proxy(a,Vector3(prev.distance_to(at)+.02,.105,.105),Color("ffc548"))
			piece.position=(at+prev)*.5
			piece.rotation.z=atan2(at.y-prev.y,at.x-prev.x)
			prev=at
	for at in pads:
		a.Kit.model("front/pad",a,at)

static func nearby(pos):
	for i in cables.size():
		for j in 2:
			if pos.distance_squared_to(cables[i][j])<4.:return i*2+j
	return -1

func near_line(pos,grounded=true):
	if !level or level.legacy:return nearby(pos)
	for i in level.wire_cells.get(level.cell(pos),[]):
		var line=level.lines[i]
		if !line.enabled or line.section not in level.allowed or (line.grounded_only and !grounded):continue
		var ends=line.points()
		for j in (2 if line.both_ways else 1):
			if pos.distance_to(ends[j])<=line.radius:return i*2+j
	return -1

func tick(body,cmd,slow):
	level=body.get_meta("front")
	var custom=level is Node and !level.legacy
	if !custom:level=null
	var state=body.motion
	var held=bool(cmd[4]&64)
	if !held:release_required=false
	if held and !release_required and active<0:use_ticks=14
	elif use_ticks>0:use_ticks-=1
	ride_delay=maxf(0.,ride_delay-state.dt)
	cooldown=maxf(0.,cooldown-state.dt)
	if last_pad>=0:
		var offset=body.position-(level.pads[last_pad].global_position if custom else pads[last_pad])
		if Vector2(offset.x,offset.z).length_squared()>(pow(level.pads[last_pad].radius,2) if custom else 1.5):last_pad=-1
	var boarding=false
	if active<0 and (state.grounded or custom):
		var grab=aimed_wire(body,cmd[2],cmd[3],true) if custom and cmd[4]&GRAB and !(state.prev&GRAB) else {}
		var end=near_line(body.position,state.grounded) if use_ticks>0 and ride_delay<=0 else -1
		if end>=0 or !grab.is_empty():
			boarding=true
			active=grab.get("id",end>>1)
			target=grab.get("dest",1-end%2)
			mount_fraction=grab.get("fraction",float(1-target))
			stage=Ride.BOARD if custom else Ride.CROSS
			if grab.get("lift",false):stage=Ride.LIFT
			flight=0
			gliding=false
			use_ticks=0
			release_required=true
			if custom:level.lines[active].play()
		elif cooldown<=0 and state.grounded:
			for i in (level.pad_cells.get(level.cell(body.position),[]) if custom else range(pads.size())):
				var pad=level.pads[i] if custom else null
				if pad and (!pad.enabled or pad.section not in level.allowed):continue
				if last_pad!=i and body.position.distance_squared_to(pad.global_position if pad else pads[i])<(pad.radius*pad.radius if pad else 1.36):
					last_pad=i
					body.velocity.y=lift
					cooldown=1.5
					if pad:
						body.velocity=pad.launch_velocity(body.global_position,state.cfg.gravity,state.dt,state.cfg.cap)
						gliding=pad.has_meta("glider")
						if pad.landing:
							flight=ceili(2.*body.velocity.y/state.cfg.gravity/state.dt)+3
							state.sprint_ticks=0
						cooldown=pad.delay
						pad.play()
					state.grounded=false
					state.grace=0
					state.slide=0
					return false
	if active<0:return false
	var jump=!boarding and cmd[4]&1 and !(state.prev&1)
	var route=level.lines[active] if custom else null
	if route and (!route.enabled or route.section not in level.allowed):
		active=-1
		return false
	if route and !route.jump_off:jump=false
	var end_pos=route.points()[target]+Vector3.UP*route.height if route else cables[active][target]+Vector3.UP*height
	if stage in [Ride.LIFT,Ride.BOARD] and route:
		var ends=route.points()
		var mount=ends[0].lerp(ends[1],mount_fraction)+Vector3.UP*route.height
		if stage==Ride.LIFT:
			if mount.y-body.position.y>.01:mount=Vector3(body.position.x,mount.y,body.position.z)
			else:stage=Ride.BOARD
		if stage==Ride.LIFT or body.position.distance_to(mount)>.26:end_pos=mount
		else:stage=Ride.CROSS
	if route and stage==Ride.CROSS and body.position.distance_to(end_pos)<.26:
		stage=Ride.LOWER
	if route and stage==Ride.LOWER:
		end_pos=route.points()[target]+Vector3.UP*.1
	if jump or (stage!=Ride.LIFT and body.position.distance_to(end_pos)<.26):
		active=-1
		stage=Ride.CROSS
		ride_delay=.45
		release_required=held
		body.velocity.y=state.cfg.jump if jump else 0.
		body.velocity.x*=.4 if jump else .15
		body.velocity.z*=.4 if jump else .15
		if route and !jump:
			# Resume held movement on the landing, without carrying the cable speed.
			var walk=Vector3(cmd[1].x,0,cmd[1].y).limit_length().rotated(Vector3.UP,cmd[2])
			var pace=state.cfg.sprint if cmd[4]&state.RUN else state.cfg.walk
			if cmd[4]&state.DUCK:pace=state.cfg.crouch
			body.velocity=walk*pace*slow
		return false
	var delta=end_pos-body.position
	# Reach the cable before crossing the first elevated obstacle, even on long spans.
	body.velocity=Vector3(delta.x,0,delta.z).limit_length(1.)*speed
	body.velocity.y=clampf(delta.y*12.,-12.,12.)
	if route:body.velocity=delta.normalized()*minf(route.speed,delta.length()/state.dt)
	body.move_and_slide()
	if state.duck and !(cmd[4]&state.DUCK) and !body.test_move(body.global_transform,Vector3.UP*.68):
		state.duck=false
		body.resize(false)
	state.prev=cmd[4]
	state.grounded=false
	state.slide=0
	state.grace=0
	state.wall=Vector3.ZERO
	state.ice=false
	state.landed=false
	state.jumped=false
	if body.is_on_wall() or body.is_on_ceiling() or (stage==Ride.LOWER and body.is_on_floor()):
		active=-1
		stage=Ride.CROSS
	return true

func pack():
	return [active,target,cooldown,release_required,last_pad,ride_delay,use_ticks,stage,flight,mount_fraction,gliding]
func restore(data):
	active=data[0]
	target=data[1]
	cooldown=data[2]
	release_required=data[3]
	last_pad=data[4]
	if data.size()>5:
		ride_delay=data[5]
		use_ticks=data[6]
		stage=data[7]
		flight=data[8]
		mount_fraction=data[9] if data.size()>9 else float(1-target)
		gliding=data.size()>10 and data[10]
