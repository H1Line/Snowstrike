extends SceneTree
func _initialize():run.call_deferred()
func run():
	var map=preload("res://Maps/Neighbourhood.tscn").instantiate()
	root.add_child(map)
	await physics_frame
	await physics_frame
	var total=0
	for section in map.get_node("Geometry").get_children():
		for ramp in section.get_children():
			if !ramp.name.begins_with("Steps") and !ramp.name.begins_with("Slide") and !ramp.name.begins_with("PloughBank") and !ramp.name.begins_with("FireEscape"):continue
			total+=1
			var hits={}
			for c in ramp.get_children():
				if !(c is CollisionShape3D) or abs(c.rotation.x)<.1:continue
				var half=c.shape.size.z*cos(c.rotation.x)*.5
				var q=PhysicsShapeQueryParameters3D.new()
				q.collision_mask=1
				q.exclude=[ramp.get_rid()]
				var box=BoxShape3D.new()
				box.size=Vector3(c.shape.size.x+.25,1.76,.18)
				q.shape=box
				for j in range(-10,ceili(half*10)+16):
					var z=half-j*.2
					var h=c.position.y+c.shape.size.y*.5-clampf(z,-half,half)*tan(c.rotation.x)
					q.transform=ramp.global_transform*Transform3D(Basis.IDENTITY,Vector3(0,h+1.08,z+c.position.z))
					for hit in root.world_3d.direct_space_state.intersect_shape(q):
						var n=hit.collider
						if n.name.begins_with("Play") or n.name.begins_with("Rope") or n.name.begins_with("Tube") or n.name.begins_with("Lookout") or n.name.begins_with("School"):continue
						if !hits.has(n.name):hits[n.name]=[n.global_position.snapped(Vector3.ONE*.1),j*.2]
			if hits:print(section.name," ",ramp.name," ",hits)
	print("Routes ",total)
	quit()
