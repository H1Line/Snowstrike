extends RefCounted

# One-metre ground navigation, derived from the authored instances at match start.
var obstacles=[]
var yards=[]

func footprint(shape,margin):
	var local=AABB()
	if shape.shape is ConvexPolygonShape3D:
		var points=shape.shape.points
		local=AABB(points[0],Vector3.ZERO)
		for point in points:local=local.expand(point)
	else:
		var size=shape.shape.size
		local=AABB(-size*.5,size)
	var bounds=shape.global_transform*local
	if bounds.position.y>1.7 or bounds.end.y<.4:return Rect2i()
	var start=Vector2(bounds.position.x,bounds.position.z)-Vector2.ONE*margin
	var end=Vector2(bounds.end.x,bounds.end.z)+Vector2.ONE*margin
	var first=Vector2i(start.ceil())
	return Rect2i(first,Vector2i(end.floor())+Vector2i.ONE-first)

func build(level,grid,extents):
	grid.region=Rect2i(-extents,extents*2+Vector2i.ONE)
	grid.diagonal_mode=AStarGrid2D.DIAGONAL_MODE_ONLY_IF_NO_OBSTACLES
	grid.default_estimate_heuristic=AStarGrid2D.HEURISTIC_OCTILE
	grid.update()
	for shape in level.find_children("*","CollisionShape3D",true,false):
		if !(shape.get_parent() is StaticBody3D) or shape.disabled or !(shape.shape is BoxShape3D or shape.shape is ConvexPolygonShape3D):continue
		if shape.get_parent().get_parent() in level.gates:continue
		var rect=footprint(shape,.55)
		if rect.has_area():obstacles.append(rect)
	for section in level.sections:
		var areas=[]
		for boundary in section.boundaries:
			for area in boundary.volumes():
				for child in area.get_children():
					if child is CollisionShape3D and child.shape is BoxShape3D and !child.disabled:
						areas.append(footprint(child,.0))
		yards.append(areas)

func open(level,grid):
	grid.fill_solid_region(grid.region,true)
	for index in yards.size():
		if !level.traversable(index):continue
		for area in yards[index]:grid.fill_solid_region(area,false)
	for obstacle in obstacles:grid.fill_solid_region(obstacle,true)
	for gate in level.gates:
		if gate.visible:grid.fill_solid_region(footprint(gate.get_node("Body/Collision"),.55),true)
