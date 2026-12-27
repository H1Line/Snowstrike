extends SceneTree
var fails=0
func _initialize():run.call_deferred()

func check(ok,label):
	if !ok:
		fails+=1
		print("FAIL ",label)

func run():
	var g=preload("res://MatchManager/match.gd").new()
	root.add_child(g)
	g.set_physics_process(false)
	g.chosen_mode=g.rules.MEGA
	g.bot_count=19
	g.host(0,false)
	await physics_frame
	await physics_frame
	var level=g.arena.level
	var p=g.players[1]
	for team in 2:
		check(g.players.values().filter(func(player):return player.team==team).size()==10,"teams")
	# Non-solid props such as pennants can obstruct a pad without blocking a launch.
	for visual in level.get_node("Geometry").find_children("Visual","MeshInstance3D",true,false):
		if visual.get_parent().scene_file_path.ends_with("/Boost.tscn"):continue
		var bounds=visual.global_transform*visual.get_aabb()
		for jump in level.pads:
			if jump.global_position.y>1:continue
			var zone=AABB(jump.global_position-Vector3(1.7,0,1.7),Vector3(3.4,2,3.4))
			check(!zone.intersects(bounds),"blocked pad "+str(jump.global_position)+" "+visual.get_parent().scene_file_path)
	for line in level.lines:
		var pts=line.points()
		for j in 2:
			p.spawn(pts[j]+Vector3.UP*.08,0)
			for tick in 280:
				p.move_local([0,Vector2.ZERO,0.,0.,64 if tick>=9 else 0,7,0])
				await physics_frame
			check(p.motion.grounded and p.position.distance_to(pts[1-j])<.7,"wire "+str(pts[j])+" to "+str(pts[1-j])+" got "+str(p.position))
	for jump in level.pads:
		if jump.has_meta("glider"):
			p.spawn(jump.global_position+Vector3.UP*.08,0)
			for tick in 125:
				p.move_local([0,Vector2.ZERO,0.,0.,0,7,0])
				await physics_frame
			check(p.motion.transit.gliding and p.position.y>38,"trampoline "+str(jump.global_position))
			continue
		p.spawn(jump.global_position+Vector3.UP*.08,0)
		var launched=false
		for tick in 245:
			p.move_local([0,Vector2.ZERO,0.,0.,0,7,0])
			await physics_frame
			if p.motion.transit.flight>0:launched=true
			if launched and p.motion.grounded:break
		check(launched and p.position.distance_to(jump.landing.global_position)<.7,"pad "+str(jump.global_position)+" to "+str(jump.landing.global_position)+" got "+str(p.position))
	for seconds in [100,115,130,240,330,405,0]:
		level.shrink(seconds)
		await physics_frame
		g.respawn_all()
		for player in g.players.values():
			check(not level.outside_front(player.position),"spawn")
		check(level.within(Vector3(209,0,0)) and level.outside_front(Vector3(209,0,0))==(seconds>100),"storm")
	print("Checked ",level.lines.size()," wires, ",level.pads.size()," pads, failures ",fails)
	quit(fails)
