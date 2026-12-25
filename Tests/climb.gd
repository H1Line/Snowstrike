extends SceneTree
var fails=0
func _initialize():run.call_deferred()
func run():
	var a=preload("res://Maps/arena.gd").new()
	root.add_child(a)
	a.box(Vector3(0,-1,0),Vector3(90,2,70))
	a.ramp(0,0,20,3.5,10,1)
	a.box(Vector3(0,1.75,-9),Vector3(20,3.5,8))
	a.ramp(-22,0,20,3.5,10,1,true)
	a.box(Vector3(-22,1.75,-9),Vector3(20,3.5,8))
	for i in 6:
		a.box(Vector3(21,.19*(i+1),-i),Vector3(8,.38*(i+1),1))
	a.box(Vector3(21,1.14,-9),Vector3(8,2.28,7))
	var p=preload("res://Player/player.tscn").instantiate()
	root.add_child(p)
	for x in [0.,21.,-22.]:
		for yaw in [0.,.42,-.42]:
			for flags in [0,2]:
				var dir=Vector3.FORWARD.rotated(Vector3.UP,yaw)
				var start=Vector3(x,.02,0)-dir*(7. if x<=0 else 3.)
				p.spawn(start,yaw)
				await physics_frame
				var drift=0.
				for i in 255:
					p.move_local([i,Vector2.UP,yaw,0.,flags,7,0])
					await physics_frame
					drift=maxf(drift,absf((p.position-start).dot(dir.cross(Vector3.UP))))
					if p.position.z< -6.5:break
				var ok=drift<.04 and p.position.z< -6.5 and p.position.y>2.2
				if !ok:fails+=1
				print("PASS " if ok else "FAIL ",x," yaw=",yaw," flags=",flags," drift=",drift," at=",p.position)
	quit(fails)
