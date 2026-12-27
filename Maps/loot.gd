extends Node3D

const C=preload("res://Inventory/catalog.gd")
const Kit=preload("res://Assets/kit.gd")
const HEIGHT=.42
var items={}
var velocities={}
var models={}
var sequence=0

func clear():
	items.clear()
	velocities.clear()
	for node in models.values():node.free()
	models.clear()

func toss(p,weapon,velocity):
	sequence+=1
	items[sequence]=[weapon,p.stock[weapon],p.position+Vector3.UP*.86]
	velocities[sequence]=velocity

func drop(p):
	for slot in [2,3]:
		var weapon=C.at_slot(p.owned,slot)
		if weapon>=0:
			var side=Vector3.RIGHT.rotated(Vector3.UP,p.yaw)
			toss(p,weapon,Vector3.UP*3.2+side*(3.55 if slot==2 else -3.55))

func step(tick):
	var space=get_world_3d().direct_space_state
	for id in items:
		if !velocities.has(id) and (tick+id)%15!=0:continue
		var pos=items[id][2]
		var v=velocities.get(id,Vector3.ZERO)
		v.y-=22./60.
		var next=pos+v/60.
		var ray=PhysicsRayQueryParameters3D.create(pos,next,1)
		var hit=space.intersect_ray(ray)
		if hit:
			next=hit.position+hit.normal*.035
			v=Vector3.ZERO
		if v.y<=0:
			var floor_hit=space.intersect_ray(PhysicsRayQueryParameters3D.create(next+Vector3.UP*.08,next-Vector3.UP*(HEIGHT+.01),1))
			if floor_hit:
				items[id][2]=floor_hit.position+Vector3.UP*HEIGHT
				velocities.erase(id)
				continue
		items[id][2]=next
		velocities[id]=v

func visible_from(p,id):
	var point=items[id][2]
	var delta=point-p.eye()
	if delta.length_squared()>4.*4.:return false
	return get_world_3d().direct_space_state.intersect_ray(PhysicsRayQueryParameters3D.create(p.eye(),point,1)).is_empty()

func aimed(p,yaw,pitch):
	var dir=Vector3.FORWARD.rotated(Vector3.RIGHT,pitch).rotated(Vector3.UP,yaw)
	var best=.72
	var choice=0
	for id in items:
		if items[id][0] in p.owned:continue
		var delta=items[id][2]-p.eye()
		var score=dir.dot(delta.normalized())-.008*delta.length()
		if score>best and visible_from(p,id):
			choice=id
			best=score
	return choice

func take(p,id):
	if !items.has(id) or !visible_from(p,id):return
	var weapon=items[id][0]
	if weapon in p.owned:return
	var previous=C.at_slot(p.owned,C.slot_for(weapon))
	if previous>=0:
		toss(p,previous,Vector3.UP*2.+Vector3.FORWARD.rotated(Vector3.UP,p.yaw)*2.8)
		p.owned.erase(previous)
	p.owned=C.equipped(p.owned+[weapon])
	p.stock[weapon]=items[id][1]
	if p.slot==previous:
		p.switch_to(weapon)
		p.cool=maxf(.23,p.cool)
	items.erase(id)
	velocities.erase(id)

func spawn_model(id):
	var root=Node3D.new()
	add_child(root)
	var gun=Kit.model(C.items[items[id][0]].model,root)
	var bounds=AABB()
	for part in gun.find_children("*","MeshInstance3D",true,false):
		var box=part.global_transform*part.get_aabb()
		bounds=box if !bounds.has_volume() else bounds.merge(box)
	var size=1.55 if C.slot_for(items[id][0])==2 else 1.05
	var factor=size/maxf(bounds.get_longest_axis_size(),.01)
	gun.scale*=factor
	gun.position=-bounds.get_center()*factor
	models[id]=root

func display(time):
	for id in models.keys():
		if !items.has(id):
			models[id].free()
			models.erase(id)
	for id in items:
		if !models.has(id):spawn_model(id)
		var node=models[id]
		node.position=items[id][2]+Vector3.UP*.06*sin(time*3+id)
		node.rotation.y=time*.64+id
