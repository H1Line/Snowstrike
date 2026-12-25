extends RefCounted
# Optional event. The server advances it, clients only reproduce its state.
var enabled=true
var arrival=20.
var travel=5.
var clock=0.
var arena
var barrier
var vehicle
var cleared=false
var extra=-1

func setup(a,bank):
	arena=a
	barrier=bank
	extra=a.drifts.size()
	a.pile(bank.position.x-2,bank.position.z+5.8)
	if a.visual:
		vehicle=a.Kit.model("front/plow",a)
	apply(0.)

func apply(t):
	clock=t
	var now=t>=arrival+travel*.5
	if cleared!=now:
		cleared=now
		barrier.visible=!now
		barrier.collision_layer=0 if now else 1
		var half=barrier.get_child(0).shape.size*.5
		for x in range(ceili(barrier.position.x-half.x),floori(barrier.position.x+half.x)+1):
			for z in range(ceili(barrier.position.z-half.z),floori(barrier.position.z+half.z)+1):
				arena.grid.set_point_solid(Vector2i(x,z),!now)
	if vehicle:
		vehicle.visible=t>=arrival and t<arrival+travel
		vehicle.position=Vector3(barrier.position.x,0,barrier.position.z+lerpf(-11.,8.,clampf((t-arrival)/travel,0.,1.)))
		arena.drift_models[extra].visible=now

# Replicate phase rather than seconds so tuning can stay on the server.
func phase():
	return clampf((clock-arrival)/travel,0.,1.) if clock>=arrival else -1.

func read(value):
	apply(0. if value<0 else arrival+value*travel)

func step(dt):
	if enabled and clock<arrival+travel:apply(clock+dt)
