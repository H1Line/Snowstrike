extends RefCounted

const DOUBLE_TICKS=25
const OVER_TICKS=8
const REACH=2.08
const GAP=.92
const PRESS=1024
var window=0
var frame=0
var start=Vector3.ZERO
var finish=Vector3.ZERO
var release=false

func pack():
	return [window,frame,release,start,finish] if frame else [window,0,release]

func restore(data):
	window=data[0]
	frame=data[1]
	release=data[2]
	if frame:
		start=data[3]
		finish=data[4]

func request(flags,edge):
	window=maxi(0,window-1)
	if !(flags&1):release=false
	if flags&128:
		window=0
		return false
	if !(edge&1 or (flags&PRESS and flags&1)):return false
	var second=window>0
	window=0 if second else DOUBLE_TICKS+1
	return second

func ray(space,a,b):
	var q=PhysicsRayQueryParameters3D.create(a,b,1)
	q.hit_from_inside=true
	return space.intersect_ray(q)

func begin(body,yaw):
	var space=body.get_world_3d().direct_space_state
	var forward=Vector3.FORWARD.rotated(Vector3.UP,yaw)
	var feet=body.global_position
	# Sample the lip, then require a supporting surface under the full landing.
	for distance in [.46,.72,GAP+.05]:
		var probe=feet+forward*distance
		var top=ray(space,probe+Vector3.UP*REACH,probe+Vector3.UP*.15)
		if !top or top.normal.y<.8:continue
		var shoulder=Vector3(feet.x,top.position.y-.12,feet.z)
		var face=ray(space,shoulder,shoulder+forward*(GAP+.01))
		if !face or face.normal.dot(forward)>-.58 or absf(face.normal.y)>.28:continue
		var destination=face.position-face.normal.slide(Vector3.UP).normalized()*.44
		var floor_hit=ray(space,destination+Vector3.UP*.21,destination)
		if !floor_hit or floor_hit.normal.y<.8:continue
		var rise=floor_hit.position.y-feet.y
		if rise>REACH or rise<.15:continue
		var lift=Vector3.UP*(rise+.06)
		var across=(destination-feet).slide(Vector3.UP)
		var transform=body.global_transform
		if body.test_move(transform,lift) or body.test_move(transform.translated(lift),across):continue
		start=feet
		finish=feet+lift+across
		frame=1
		window=0
		return true
	return false

func lift_ticks():
	return clampi(ceili((finish.y-start.y)*5.),4,11)

# Both cameras use the same reach and pull phases, including after reconciliation.
func pose():
	if !frame:return Vector2.ZERO
	var t=float(frame-1)/(lift_ticks()+OVER_TICKS)
	return Vector2(smoothstep(0.,.20,t)*(1.-smoothstep(.59,1.,t)),smoothstep(.16,.68,t))

func advance(body,state,flags):
	# Move the capsule in two swept legs, checking again for moving blockers.
	var up_ticks=lift_ticks()
	var high=Vector3(start.x,finish.y,start.z)
	var next=start.lerp(high,smoothstep(0.,float(up_ticks),float(frame)))
	if frame>up_ticks:
		next=high.lerp(finish,smoothstep(0.,float(OVER_TICKS),float(frame-up_ticks)))
	var step=next-body.global_position
	state.prev=flags
	state.wall=Vector3.ZERO
	state.grace=0.
	state.grounded=false
	state.landed=false
	state.jumped=false
	state.ice=false
	state.slide=0.
	state.sprint_ticks=0
	state.dash_ticks=0
	body.velocity=Vector3.ZERO
	if step.length()>.5 or body.move_and_collide(step):
		frame=0
		return
	frame+=1
	if frame>up_ticks+OVER_TICKS:
		frame=0
		release=bool(flags&1)
		body.velocity=Vector3.DOWN*5.
		body.move_and_slide()
		state.grounded=body.is_on_floor()
		state.landed=state.grounded
		state.slope=body.get_floor_normal() if state.grounded else Vector3.UP
