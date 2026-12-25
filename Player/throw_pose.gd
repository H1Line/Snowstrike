extends RefCounted
# Both perspectives use the same release timing. The hand passes the ear,
# swings out ahead, finishes low, then comes back for the next ball.
const duration=.46
var lift=0.0
var peak=0.0
var time=1.0

func advance(dt,draw,release):
	if release:
		peak=lift # Release from the current pose, even for a one-tick tap.
		time=0.0
	time=minf(1,time+dt/duration)
	if time>=1.0:
		lift=lerpf(lift,draw,1-exp(-dt*(32 if draw>0 else 21)))
	else:
		lift=peak*(1-smoothstep(.03,.46,time))

func sweep():
	return smoothstep(0,.4,time)*(1-smoothstep(.42,.99,time))

func position(idle,raised,through,low):
	if time>=1.0:return idle.lerp(raised,lift)
	var start=idle.lerp(raised,peak)
	if time<.43:
		var t=smoothstep(.0,.43,time)
		return start.bezier_interpolate(through,Vector3(through.x,low.y+.23,through.z),low,t)
	return low.lerp(idle,smoothstep(.43,1.,time))