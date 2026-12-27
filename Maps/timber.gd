extends Node3D
# World grid. Horizontal wall normals share a key on either side of the same edge.
enum { WALL, FLOOR, STAIRS, ROOF, SIDE }
const HP=[72,54,54,54,72]
const CELL=2.7
const HALF=CELL*.5
const REACH=8.
const CORNERS=[Vector3(-HALF,0,-HALF),Vector3(-HALF,0,HALF),Vector3(HALF,0,HALF),Vector3(HALF,0,-HALF)]
const NORTH=Vector3(0,0,-1)
signal destroyed(attacker,team)
var pieces={}
var joints={}
var cooldown={}
var snapshot=PackedByteArray()
var dirty=false
var highlight
var selected=[]
var visual=DisplayServer.get_name()!="headless"

func clear():
	for piece in pieces.values():piece.body.free()
	pieces.clear()
	joints.clear()
	cooldown.clear()
	dirty=true
	select([])

func location(key):
	return Vector3(key.x*CELL,key.y*CELL,key.z*CELL)

func sectors(kind,mask):
	var groups=[]
	var center=Vector3.UP*CELL*.5
	if kind==STAIRS:
		var high=NORTH.rotated(Vector3.UP,mask*PI/2).round()
		for i in 4:
			var a=CORNERS[(i+3)%4]
			var b=CORNERS[i]
			groups.append([[center,a+center*(1.+a.dot(high)/HALF),b+center*(1.+b.dot(high)/HALF)]])
		return groups
	for i in 4:
		var corner=CORNERS[i]
		if kind==ROOF:
			var a=corner+(Vector3.ZERO if mask&(1<<i) else Vector3.UP*CELL)
			var triangles=[]
			for j in [(i+1)%4,(i+3)%4]:
				var b=CORNERS[j]+(Vector3.ZERO if mask&(1<<j) else Vector3.UP*CELL)
				triangles.append([a,(a+b)*.5,center])
			groups.append(triangles)
		else:
			var x=corner.x
			var z=corner.z
			var q=[corner,Vector3(x,0,0),Vector3.ZERO,Vector3(0,0,z)]
			if kind!=FLOOR:
				for j in 4:
					var v=q[j]
					var y=HALF-v.z
					q[j]=Vector3(v.x,y,-HALF) if kind==WALL else Vector3(-HALF,y,v.x)
			groups.append([[q[0],q[1],q[2]],[q[0],q[2],q[3]]])
	return groups

func enabled(kind,mask,i):
	return kind in [STAIRS,ROOF] or mask&(1<<i)!=0

func prism(triangle,axis):
	var points=PackedVector3Array()
	for v in triangle:
		points.append(v+axis*.07)
		points.append(v-axis*.07)
	return points

func collider(body,points):
	var hull=CollisionShape3D.new()
	hull.shape=ConvexPolygonShape3D.new()
	hull.shape.points=points
	body.add_child(hull)

func geometry(key,mask):
	var kind=key.w
	var groups=sectors(kind,mask)
	var axis=Vector3.BACK if kind==WALL else (Vector3.RIGHT if kind==SIDE else Vector3.UP)
	var body=StaticBody3D.new()
	body.position=location(key)
	body.set_meta("timber",key)
	var anchors={}
	if kind==STAIRS:
		var ramp=CollisionShape3D.new()
		ramp.shape=BoxShape3D.new()
		ramp.shape.size=Vector3(CELL,.10,CELL*sqrt(2.))
		ramp.position.y=HALF
		ramp.basis=Basis(Vector3.UP,mask*PI/2)*Basis(Vector3.RIGHT,PI/4.)
		body.add_child(ramp)
	var mesh=SurfaceTool.new()
	if visual:mesh.begin(Mesh.PRIMITIVE_TRIANGLES)
	for i in 4:
		if !enabled(kind,mask,i):continue
		for tri in groups[i]:
			for vertex in tri:anchors[Vector3i(((body.position+vertex)*4./CELL).round())]=true
			if kind==STAIRS:continue
			var points=prism(tri,axis)
			collider(body,points)
			if !visual:continue
			for index in [0,2,4,5,3,1,0,1,2,2,1,3,2,3,4,4,3,5,4,5,0,0,5,1]:
				var v=points[index]
				var uv=Vector2(v.x,v.z)
				if kind==WALL:uv=Vector2(v.x,v.y)
				elif kind==SIDE:uv=Vector2(v.z,v.y)
				mesh.set_uv(uv)
				mesh.add_vertex(v)
	if visual:
		if kind==STAIRS:
			# One continuous ramp for skates, individual treads for the visible staircase.
			var step=CELL/12.
			for i in 12:
				var riser=Vector3(-HALF,i*step,HALF-i*step)
				var top=riser+Vector3.UP*step
				var back=top+Vector3.FORWARD*step
				for pair in [[riser,top],[top,back],[back,riser]]:
					for index in [0,1,2,2,1,3]:
						var v=pair[index%2]+Vector3.RIGHT*(CELL if index>1 else 0.)
						mesh.set_uv(Vector2(v.x,v.y-v.z))
						mesh.add_vertex(v.rotated(Vector3.UP,mask*PI/2.))
		mesh.generate_normals()
		var art=MeshInstance3D.new()
		art.mesh=mesh.commit()
		art.material_override=preload("res://Maps/timber.tres")
		body.add_child(art)
	return {"body":body,"anchors":anchors.keys(),"groups":groups,"mask":mask,"hp":HP[kind],"rooted":false}

func remove(key):
	var piece=pieces[key]
	for point in piece.anchors:
		joints[point].erase(key)
		if joints[point].is_empty():joints.erase(point)
	piece.body.free()
	pieces.erase(key)
	if selected and selected[0]==key:select([])
	dirty=true

func insert(key,piece):
	if pieces.has(key):remove(key)
	pieces[key]=piece
	for point in piece.anchors:
		if !joints.has(point):joints[point]=[]
		joints[point].append(key)
	add_child(piece.body)
	dirty=true

func collapse():
	var supported={}
	var stack=[]
	for key in pieces:
		if pieces[key].rooted:stack.append(key)
	while stack:
		var key=stack.pop_back()
		if supported.has(key):continue
		supported[key]=true
		for point in pieces[key].anchors:
			for other in joints[point]:
				if !supported.has(other):stack.append(other)
	for key in pieces.keys():
		if !supported.has(key):remove(key)

func damage(key,power,attacker=null):
	var piece=pieces.get(key)
	if !piece:return
	piece.hp-=power
	dirty=true
	if piece.hp<=0:
		destroyed.emit(attacker,piece.get("team",-1))
		remove(key)
		collapse()

func aim(origin,dir):
	var space=get_world_3d().direct_space_state
	var hit=space.intersect_ray(PhysicsRayQueryParameters3D.create(origin,origin+dir*REACH,1))
	var best=REACH
	if hit:best=origin.distance_to(hit.position)+.14
	var found=[]
	# Missing panels still participate in picking so they can be put back.
	for key in pieces:
		var local=origin-location(key)
		if local.length_squared()>144:continue
		var groups=pieces[key].groups
		for i in 4:
			for tri in groups[i]:
				var at=Geometry3D.ray_intersects_triangle(local,dir,tri[0],tri[1],tri[2])
				if at!=null and local.distance_to(at)<best:
					best=local.distance_to(at)
					found=[key,i]
	return found

func select(target):
	if target==selected:return
	selected=target
	if highlight:highlight.free()
	if !target:return
	var key=target[0]
	var piece=pieces[key]
	var mesh=SurfaceTool.new()
	mesh.begin(Mesh.PRIMITIVE_TRIANGLES)
	for i in 4:
		var on=piece.mask==i if key.w==STAIRS else bool(piece.mask&(1<<i))
		var color=Color("50d5ffb0") if on else Color("ff745aa8")
		if i==target[1]:color=Color("ffd976dc") if on else Color("f03959e0")
		var center=Vector3.ZERO
		for tri in piece.groups[i]:
			for v in tri:center+=v
		center/=3.*piece.groups[i].size()
		for tri in piece.groups[i]:
			for v in tri:
				mesh.set_color(color)
				mesh.add_vertex(v.lerp(center,.032))
		if key.w==STAIRS:
			var a=piece.groups[i][0][1]
			var b=piece.groups[i][0][2]
			var out=(a+b)*.5-piece.groups[i][0][0]
			var wing=(a-b)*.13
			mesh.set_color(Color.WHITE)
			mesh.add_vertex(center+out*.16)
			mesh.add_vertex(center-out*.14+wing)
			mesh.add_vertex(center-out*.14-wing)
	var mat=StandardMaterial3D.new()
	mat.vertex_color_use_as_albedo=true
	mat.transparency=BaseMaterial3D.TRANSPARENCY_ALPHA
	mat.shading_mode=BaseMaterial3D.SHADING_MODE_UNSHADED
	mat.cull_mode=BaseMaterial3D.CULL_DISABLED
	mat.no_depth_test=true
	highlight=MeshInstance3D.new()
	highlight.mesh=mesh.commit()
	highlight.material_override=mat
	highlight.position=location(key)
	add_child(highlight)

func target_cell(p,action,dir,turn):
	var forward=NORTH.rotated(Vector3.UP,turn*PI/2).round()
	var point=p.position
	var kind=action
	if action==WALL:
		if forward.x!=0:kind=SIDE
		point+=forward*.55
	else:
		if dir.y>-.6:point+=forward*CELL
		if dir.y>.53:point.y+=CELL
	var key=Vector4i(roundi(point.x/CELL),maxi(0,roundi(point.y/CELL)),roundi(point.z/CELL),kind)
	if kind==WALL and forward.z>0:key.z+=1
	if kind==SIDE and forward.x>0:key.x+=1
	return key

func valid(piece,key,p):
	var space=get_world_3d().direct_space_state
	var query=PhysicsShapeQueryParameters3D.new()
	query.collision_mask=3
	var underfoot=key.w==FLOOR and p.position.y>=piece.body.position.y-.01
	if underfoot:query.exclude=[p.get_rid()]
	for shape in piece.body.get_children():
		if !(shape is CollisionShape3D):continue
		query.shape=shape.shape
		query.transform=piece.body.transform*shape.transform
		for hit in space.intersect_shape(query):
			if hit.collider.has_meta("timber"):continue
			if hit.collider==get_parent().get_node("Geometry/Ground"):continue
			return false
	var linked=false
	for point in piece.anchors:
		if absi(point.x)>310 or absi(point.z)>310 or point.y>112:return false
		if point.y==0:piece.rooted=true
		if joints.has(point) and (joints[point].size()>1 or joints[point][0]!=key):linked=true
		if piece.rooted:continue
		var pos=Vector3(point)*CELL*.25
		var ray=PhysicsRayQueryParameters3D.create(pos+Vector3.UP*.15,pos-Vector3.UP*.2,1)
		var hit=space.intersect_ray(ray)
		if hit and !hit.collider.has_meta("timber") and !hit.collider.has_meta("placed"):piece.rooted=true
	# Edits can remove the last support. collapse() handles the result.
	return linked or piece.rooted or pieces.has(key)

func act(p,action,yaw,pitch,tick):
	if tick<cooldown.get(p.uid,0):return
	cooldown[p.uid]=tick+1
	var turn=posmod(roundi(yaw/(PI/2)),4)
	var dir=Vector3.FORWARD.rotated(Vector3.RIGHT,pitch).rotated(Vector3.UP,yaw)
	var key
	var mask=turn if action==STAIRS else 15
	var edit=action==4
	if edit:
		var target=aim(p.eye(),dir)
		if !target:return
		key=target[0]
		mask=target[1] if key.w==STAIRS else pieces[key].mask^(1<<target[1])
		if !mask and key.w in [WALL,SIDE,FLOOR]:
			remove(key)
			collapse()
			return
	else:
		key=target_cell(p,action,dir,turn)
		if pieces.has(key):return
		var point=location(key)
		if key.w==WALL:point.z-=HALF
		if key.w==SIDE:point.x-=HALF
		var ray=PhysicsRayQueryParameters3D.create(p.eye(),point+Vector3.UP*HALF,1)
		var hit=get_world_3d().direct_space_state.intersect_ray(ray)
		if hit and !hit.collider.has_meta("timber"):return
		if action in [ROOF,STAIRS] and pieces.has(Vector4i(key.x,key.y,key.z,ROOF if action==STAIRS else STAIRS)):return
	var piece=geometry(key,mask)
	if !valid(piece,key,p):
		piece.body.free()
		return
	piece.team=pieces[key].team if edit else p.team
	if edit:piece.hp=pieces[key].hp
	insert(key,piece)
	if edit:collapse()

func pack():
	if dirty:
		snapshot=PackedByteArray()
		for key in pieces:
			var piece=pieces[key]
			snapshot.append_array(PackedByteArray([key.x+128,key.y,key.z+128,key.w,piece.mask,piece.hp]))
		dirty=false
	return snapshot

func read(data):
	if data==snapshot:return
	var seen={}
	for i in range(0,data.size(),6):
		var key=Vector4i(data[i]-128,data[i+1],data[i+2]-128,data[i+3])
		seen[key]=true
		if !pieces.has(key) or pieces[key].mask!=data[i+4]:insert(key,geometry(key,data[i+4]))
		pieces[key].hp=data[i+5]
	for key in pieces.keys():
		if !seen.has(key):remove(key)
	snapshot=data
	dirty=false
