extends RefCounted
# Bridge for the existing prototype. No layout constants in match rules.
static func attach(arena,level):
	var front=arena.front
	level.legacy=front
	for i in front.targets.size():
		var s=preload("res://Level/Scenes/Sector.tscn").instantiate()
		level.add_child(s)
		s.title="Сектор "+str(i+1)
		s.order=i
		s.final_sector=i==front.targets.size()-1
		for j in front.targets[i].size():
			var z=preload("res://Level/Scenes/CaptureZone.tscn").instantiate()
			s.add_child(z)
			z.title=String.chr(65+j)
			z.position=front.targets[i][j]
			z.final_zone=s.final_sector
			z.get_node("Area/Collision").shape.size=Vector3(13,10,13)
			z.get_node("Area").position.y=0
		for team in 2:
			for offset in [-6.,6.,0.,3.,-3.]:
				var m=preload("res://Level/Scenes/TeamSpawn.tscn").instantiate()
				s.add_child(m)
				m.team=team
				m.position=Vector3(front.spawns[i][team],.12,offset)
				m.rotation.y=-PI/2 if team==0 else PI/2
		for lane in [-1,0,1]:
			var x0=-float(front.extents.x) if i==0 else edge(front,i-1,lane)
			var x1=float(front.extents.x) if s.final_sector else edge(front,i,lane)
			var b=preload("res://Level/Scenes/SectorBoundary.tscn").instantiate()
			s.add_child(b)
			b.position=Vector3((x0+x1)*.5,0,lane*28.)
			b.get_node("Area/Collision").shape.size=Vector3(x1-x0+.03,36,20.05 if lane==0 else 36.05)
	for at in arena.drifts:
		for i in level.get_child_count():
			if i==front.gates.size() or at.x<edge(front,i,0 if absf(at.z)<10 else signi(int(at.z))):
				arena.drift_sectors.append(i)
				break

static func edge(front,i,lane):
	return front.gates[i]+(0. if lane==0 else front.flank_offsets[i][int(lane>0)])
