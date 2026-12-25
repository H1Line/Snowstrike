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
var previous=false
var last_pad=-1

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
	for i in level.lines.size():
		var line=level.lines[i]
		if !line.enabled or line.section not in level.allowed or (line.grounded_only and !grounded):continue
		var ends=line.points()
		for j in (2 if line.both_ways else 1):
			if pos.distance_to(ends[j])<=line.radius:return i*2+j
	return -1

func tick(body,cmd):
	level=body.get_meta("front")
	var custom=level is Node and !level.legacy
	if !custom:level=null
	var state=body.motion
	var held=bool(cmd[4]&64)
	var use=held and !previous
	previous=held
	cooldown=maxf(0.,cooldown-state.dt)
	if last_pad>=0:
		var offset=body.position-(level.pads[last_pad].global_position if custom else pads[last_pad])
		if Vector2(offset.x,offset.z).length_squared()>(pow(level.pads[last_pad].radius,2) if custom else 1.5):last_pad=-1
	if active<0 and (state.grounded or custom) and cooldown<=0:
		var end=near_line(body.position,state.grounded) if use else -1
		if end>=0:
			active=end>>1
			target=1-end%2
			if custom:level.lines[active].play()
		else:
			for i in (level.pads.size() if custom else pads.size()):
				var pad=level.pads[i] if custom else null
				if pad and (!pad.enabled or pad.section not in level.allowed):continue
				if state.grounded and last_pad!=i and body.position.distance_squared_to(pad.global_position if pad else pads[i])<(pad.radius*pad.radius if pad else 1.36):
					last_pad=i
					body.velocity.y=lift
					cooldown=1.5
					if pad:
						body.velocity=(pad.global_basis*pad.direction).normalized()*pad.force
						cooldown=pad.delay
						pad.play()
					state.grounded=false
					state.grace=0
					state.slide=0
					return false
	if active<0:return false
	var jump=cmd[4]&1 and !(state.prev&1)
	var route=level.lines[active] if custom else null
	if route and (!route.enabled or route.section not in level.allowed):
		active=-1
		return false
	if route and !route.jump_off:jump=false
	var end_pos=route.points()[target]+Vector3.UP*route.height if route else cables[active][target]+Vector3.UP*height
	if jump or body.position.distance_to(end_pos)<.26:
		active=-1
		cooldown=.45
		body.velocity.y=state.cfg.jump if jump else 0.
		body.velocity.x*=.4 if jump else .15
		body.velocity.z*=.4 if jump else .15
		return false
	var delta=end_pos-body.position
	# Reach the cable before crossing the first elevated obstacle, even on long spans.
	body.velocity=Vector3(delta.x,0,delta.z).limit_length(1.)*speed
	body.velocity.y=clampf(delta.y*12.,-12.,12.)
	if route:body.velocity=delta.normalized()*minf(route.speed,delta.length()/state.dt)
	body.move_and_slide()
	state.prev=cmd[4]
	state.grounded=false
	state.slide=0
	state.grace=0
	state.wall=Vector3.ZERO
	state.ice=false
	state.landed=false
	state.jumped=false
	if body.is_on_wall() or body.is_on_ceiling():active=-1
	return true

func pack():
	return [active,target,cooldown,previous,last_pad]
func restore(data):
	active=data[0]
	target=data[1]
	cooldown=data[2]
	previous=data[3]
	last_pad=data[4]
