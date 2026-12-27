extends RefCounted

var nodes={}
var mesh=preload("res://Maps/supply_mesh.gd").new()

func clear():
	for node in nodes.values():node.free()
	nodes.clear()

func model(parent,kind):
	if kind=="crate":return mesh.make(parent,kind)
	if kind=="drone":
		var drone=mesh.make(parent,kind)
		for j in 4:mesh.make(drone,"rotor",Vector3(1.43,.654,1.43).rotated(Vector3.UP,j*PI/2))
		return drone
	if kind=="launcher":
		var base=mesh.make(parent,kind)
		mesh.make(base,"rocket",Vector3.UP*1.664)
		for j in 4:
			var at=Vector3(.421,1.345,.421).rotated(Vector3.UP,j*PI/2.)
			mesh.make(base,"rocket",at).rotation=Vector3(.189,PI/4+j*PI/2,0)
		return base
	var root=Node3D.new()
	parent.add_child(root)
	if kind=="flight":
		for j in 5:mesh.make(root,"trail")
	else:
		var radius=8. if kind=="warning" else 1.
		var mat=StandardMaterial3D.new()
		mat.albedo_color=Color("ec473d") if kind=="warning" else Color("4cfaff")
		mat.shading_mode=BaseMaterial3D.SHADING_MODE_UNSHADED
		var dash=BoxMesh.new()
		dash.size=Vector3(.13,.12,radius*.21)
		dash.material=mat
		for j in 24:
			var segment=MeshInstance3D.new()
			segment.mesh=dash
			segment.position=Vector3(radius,.08,0).rotated(Vector3.UP,j*TAU/24)
			segment.rotation.y=j*TAU/24
			root.add_child(segment)
	return root

func show_at(s,used,id,kind,pos):
	var key=str(id,kind)
	used[key]=true
	if !nodes.has(key):nodes[key]=model(s,kind)
	nodes[key].position=pos
	return nodes[key]

func update(g):
	var s=g.arena.level.supply
	var now=g.rules.time
	var used={}
	for id in g.players:
		for package in s.packages(id):
			var flying=package.state==s.FLIGHT
			var left=maxf(0.,package.time-now) if flying else package.time-now
			var at=g.players[id].position if flying else package.pos
			var high=Vector3(at.x,maxf(48.,at.y+12.),at.z)
			var origin=package.origin.rotated(Vector3.UP,PI/2 if package.id%2 else 0.)
			var pos=origin.lerp(high,smoothstep(0.,package.duration-3.,package.duration-left)).lerp(at,smoothstep(0.,3.,3.-left))
			show_at(s,used,package.id,"crate",pos)
			if left> -3.:
				var drone=show_at(s,used,package.id,"drone",pos.lerp(high,smoothstep(0.,3.,-left))+Vector3.UP*1.85)
				for rotor in drone.get_children():rotor.rotation.y=now*41.*(1 if rotor.get_index()%2 else -1)
		var order=s.orders.get(id)
		if !order:continue
		if order.state==s.READY:show_at(s,used,id,"launcher",order.pos)
		elif order.state==s.BAG and id==g.net.local and g.ui.delivery.placing:
			var point=s.site(g.players[id],g.local_cmd[2])
			if point!=null:show_at(s,used,id,"preview",point)
	for id in s.shots:
		var shot=s.shots[id]
		var t=clampf((now-shot[2])/s.FUSE,0.,1.)
		var fleet=show_at(s,used,id,"flight",Vector3.ZERO)
		show_at(s,used,id,"warning",shot[1])
		for j in s.OFFSETS.size():
			var r=fleet.get_child(j)
			var spread=s.OFFSETS[j]*(.14+sin(t*PI)*1.25)
			var delta=shot[1]+s.OFFSETS[j]*.86-shot[0]
			r.position=shot[0]+spread+delta*smoothstep(0.,1.,t)+Vector3.UP*220.*t*(1.-t)
			var velocity=delta*6.*t*(1.-t)+Vector3.UP*220.*(1.-2.*t)
			if !velocity.is_zero_approx():r.quaternion=Quaternion(Vector3.UP,velocity.normalized())
	for key in nodes.keys():
		if !used.has(key):
			nodes[key].free()
			nodes.erase(key)
