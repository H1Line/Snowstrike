extends SceneTree
var fails=0
func check(ok,label):
	if !ok:fails+=1
	print("PASS " if ok else "FAIL ",label)
func _initialize():run.call_deferred()
func run():
	var g=preload("res://MatchManager/match.gd").new()
	root.add_child(g)
	g.chosen_mode=3
	g.bot_count=9
	g.host(0,false)
	g.set_physics_process(false)
	var a=g.arena
	var s=g.rules.assault
	await physics_frame
	var space=a.get_world_3d().direct_space_state
	check(a.extents==Vector2i(74,46),"expanded front")
	for idx in s.sectors.size():
		a.front.unlock(idx)
		await physics_frame
		for i in a.front.gates.size():
			check(a.front.doors[i].size()==5,"five gates per border")
			for side in [-1,1]:
				var x=int(a.front.gates[i]+a.front.flank_offsets[i][int(side>0)])
				var path=a.grid.get_id_path(Vector2i(x-2,36*side),Vector2i(x+2,36*side))
				check(path.is_empty()==(i>=idx),"outer path respects sector "+str(idx))
			for door in a.front.doors[i]:
				var at=Vector3(door.position.x,1,door.position.z)
				check(space.intersect_ray(PhysicsRayQueryParameters3D.create(at-Vector3.RIGHT*1.3,at+Vector3.RIGHT*1.3,1)).is_empty()==(i<idx),"gate "+str(at))
				check(a.grid.is_point_solid(Vector2i(at.x,roundi(at.z)))==(i>=idx),"grid gate")
		for pos in s.sectors[idx]:
			var reachable=0
			var sheltered=0
			for j in 12:
				var ray=Vector3.RIGHT.rotated(Vector3.UP,j*TAU/12)
				var eye=pos+Vector3.UP*1.57
				if !space.intersect_ray(PhysicsRayQueryParameters3D.create(eye,eye+ray*6.4,1)).is_empty():
					sheltered+=1
				elif space.intersect_ray(PhysicsRayQueryParameters3D.create(pos+Vector3.UP*.5,pos+Vector3.UP*.5+ray*8,1)).is_empty():
					reachable+=1
			check(reachable>=2 and sheltered>=2,"routes and cover "+str(pos)+" open="+str(reachable)+" protected="+str(sheltered))
			var clear=true
			for x in a.front.spawns[idx]:
				for z in [-6,0,6,-3,3]:
					var path=a.grid.get_id_path(Vector2i(x,z),Vector2i(pos.x,pos.z))
					if path.is_empty():clear=false
					for at in path:
						if idx<2 and at.x>=a.front.gates[idx]:clear=false
			check(clear,"all starts reach "+str(pos))
		var start_a=Vector3(a.front.spawns[idx][0],1.57,0)
		var start_b=Vector3(a.front.spawns[idx][1],1.57,0)
		var exposed=[]
		for za in [-6,-3,0,3,6]:
			for zb in [-6,-3,0,3,6]:
				start_a.z=za
				start_b.z=zb
				if space.intersect_ray(PhysicsRayQueryParameters3D.create(start_a,start_b,1)).is_empty():exposed.append(Vector2i(za,zb))
		check(exposed.is_empty(),"separate spawn sightlines "+str(idx)+" "+str(exposed))
	for i in a.drifts.size():
		a.level.activate(a.drift_sectors[i],-1)
		var at=a.drifts[i]
		var floor_hit=space.intersect_ray(PhysicsRayQueryParameters3D.create(at+Vector3.UP*4,at-Vector3.UP*.15,1))
		check(a.drift_at(at)==i and floor_hit and absf(floor_hit.position.y-at.y)<.18,"pile "+str(i))
	check(!a.front.plow.enabled,"legacy event disabled")
	a.level.activate(0,-1)
	g.set_physics_process(true)
	g.rules.prep=0
	var seen=[false,false,false,false]
	for n in 810:
		await physics_frame
		for p in g.players.values():
			if p.uid>=0:continue
			for i in 2:
				if i in a.level.occupied(p.position):seen[2*p.team+i]=true
	check(!seen.has(false),"both teams reach both opening points "+str(seen))
	print("FAILURES ",fails)
	quit(fails)
