@tool
extends Node3D
const Component=preload("res://Level/component.gd")
const ZONE=256
const LIMIT=512
@export var title="Техническая карта"
@export var horn:Node3D
var sections=[]
var gates=[]
var devices=[]
var pads=[]
var lines=[]
# Static launch sites span every sector. Store indices in authored order,
# including both cells when a trigger straddles a cell boundary.
var pad_cells={}
var wire_cells={}

var allowed=[]
var area_index={}
var safe={}
var legacy
var errors=[]
var signature=""
var active=-1
var old=-1
var exit_only=-1
signal access_changed

static func cell(pos:Vector3)->Vector2i:
	return Vector2i(floori(pos.x/12.),floori(pos.z/12.))

func index_site(cells,point,radius,index):
	var lo=cell(point-Vector3.ONE*radius)
	var hi=cell(point+Vector3.ONE*radius)
	for x in range(lo.x,hi.x+1):
		for z in range(lo.y,hi.y+1):
			var key=Vector2i(x,z)
			if !cells.has(key):cells[key]=[]
			if !cells[key].has(index):cells[key].append(index)

func index_transit():
	pad_cells.clear()
	wire_cells.clear()
	for i in pads.size():index_site(pad_cells,pads[i].global_position,pads[i].radius,i)
	for i in lines.size():
		for point in lines[i].points():index_site(wire_cells,point,lines[i].radius,i)

func _ready():
	if !Engine.is_editor_hint() and OS.has_feature("editor"):preview.call_deferred()

func preview():
	if get_tree().current_scene!=self:return
	var game=load("res://main.tscn").instantiate()
	game.set_meta("preview",true)
	game.assault_map=load(scene_file_path)
	var tree=get_tree()
	tree.root.remove_child(self)
	tree.root.add_child(game)
	tree.current_scene=game
	game.chosen_mode=3
	game.host(0,false)
	queue_free()

func validate():
	errors=[]
	sections=[]
	gates=[]
	devices=[]
	pads=[]
	lines=[]
	area_index={}
	if horn and (!is_instance_valid(horn) or !horn.has_method("signal_use")):errors.append("Нужна сцена HopeHorn")
	var layout=[scene_file_path]
	var ids={}
	var orders={}
	var nodes=find_children("*","Node3D",true,false)
	for n in nodes:
		if !n.has_method("is_section") and !(n is Component):continue
		var id=n.key if n.key!="" else str(get_path_to(n))
		if ids.has(id):errors.append("Повтор ID "+id)
		ids[id]=true
		layout.append([n.kind if legacy and n is Component else (n.order if legacy else id),n.global_position])
		if n.has_method("is_section"):
			n.clear()
			if orders.has(n.order):errors.append("Повтор порядка сектора "+str(n.order))
			orders[n.order]=true
			layout.append(n.order)
			sections.append(n)
	if sections.is_empty():errors.append("Добавьте Sector")
	sections.sort_custom(func(a,b):return a.order<b.order)
	for n in nodes:
		if !(n is Component):continue
		if n.kind=="horn":
			if horn and horn!=n:errors.append("Разрешён один HopeHorn")
			horn=n
			continue
		var s=n.owner_sector()
		n.section=sections.find(s)
		if n.section<0:
			errors.append(str(n.name)+" — не указан сектор")
			continue
		match n.kind:
			"zone","boundary":
				if n.kind=="zone":s.zones.append(n)
				else:s.boundaries.append(n)
				if n.volumes().is_empty():errors.append(str(n.name)+" — нет Area3D")
				for a in n.volumes():
					if !a or !is_ancestor_of(a) or !a.get_children().any(func(c):return c is CollisionShape3D and c.shape!=null and !c.disabled):
						errors.append(str(n.name)+" — отсутствует форма")
						continue
					if area_index.has(a):errors.append(str(n.name)+" — область уже используется")
					area_index[a]=n
					if !Engine.is_editor_hint():a.collision_layer=ZONE if n.kind=="zone" else LIMIT
			"spawn":s.starts[n.team].append(n)
			"gate":
				n.other=sections.find(n.destination)
				if n.other<0 or absi(n.other-n.section)!=1:errors.append(str(n.name)+" — нужен соседний сектор")
				gates.append(n)
				s.gates.append(n)
			"zip":
				lines.append(n)
				if n.points()[0].distance_to(n.points()[1])<.1:errors.append(str(n.name)+" — совпадают концы")
			"pad":
				pads.append(n)
				if n.direction.is_zero_approx():errors.append(str(n.name)+" — нулевое направление")
			"wall","generator","plow","use":
				devices.append(n)
				if !Engine.is_editor_hint():n.level=self
				if !n.settings or !n.settings.has_method("is_object_config"):errors.append(str(n.name)+" — нет Object.tres")
				if n.kind=="generator" and n.targets.is_empty():errors.append(str(n.name)+" — добавьте цели")
				for target in n.targets:
					if !target or !is_ancestor_of(target) or !(target is Component) or target.kind not in ["pad","zip","use","plow"]:errors.append(str(n.name)+" — неверная цель")
	for i in sections.size():
		var s=sections[i]
		var prefix=s.label()+" — "
		if s.final_sector!=(i==sections.size()-1):errors.append(prefix+"финальным должен быть только последний сектор")
		if s.starts[0].is_empty() or s.starts[1].is_empty():errors.append(prefix+"нужны точки появления обеих команд")
		if s.boundaries.is_empty():errors.append(prefix+"нет границы")
		if !s.zones.any(func(z):return z.required):errors.append(prefix+"нет обязательной территории")
		if s.zones.any(func(z):return z.final_zone)!=s.final_sector or s.zones.any(func(z):return z.final_zone and !z.required):
			errors.append(prefix+"проверьте финальную территорию")
		if !legacy and i>0 and !gates.any(func(g):return mini(g.section,g.other)==i-1 and maxi(g.section,g.other)==i):
			errors.append(prefix+"нет прохода к предыдущему сектору")
	if !legacy and errors.is_empty():index_transit()
	signature=str(layout).sha256_text()
	return errors

func reset():
	safe.clear()
	for d in devices:d.reset()
	if horn:horn.hide()
	for s in sections:
		for z in s.zones:z.show_claim(false)

func activate(index,previous,evacuating=-1):
	if active==index and old==previous and exit_only==evacuating:return
	active=index
	old=previous
	exit_only=evacuating
	allowed=[active]
	if previous>=0:allowed.append(previous)
	safe.clear()
	for gate in gates:gate.open(traversable(gate.section) and traversable(gate.other))
	access_changed.emit()
	if legacy:legacy.transition_gate(mini(index,maxi(previous,exit_only)))

func traversable(index):
	return index in allowed or (exit_only>=0 and index==exit_only)

func query(pos,mask):
	var q=PhysicsPointQueryParameters3D.new()
	q.position=pos+Vector3.UP*.65
	q.collision_mask=mask
	q.collide_with_bodies=false
	q.collide_with_areas=true
	var found={}
	for hit in get_world_3d().direct_space_state.intersect_point(q,maxi(32,area_index.size()*4)):
		var n=area_index.get(hit.collider)
		if n and traversable(n.section):found[n]=true
	return found

func occupied(pos):
	var out=[]
	for z in query(pos,ZONE):
		if z.section==active:out.append(sections[active].zones.find(z))
	return out

func within(pos):
	for boundary in query(pos,LIMIT):
		if boundary.section in allowed:return true
	return false

func outside_front(pos):
	return exit_only>=0 and !within(pos)

func needs_exit(pos):
	if outside_front(pos):return true
	# A capsule can already be counted inside while still straddling a doorway.
	for gate in gates:
		if gate.visible or exit_only not in [gate.section,gate.other]:continue
		var door=gate.get_node_or_null("Body/Collision")
		if door and door.shape is BoxShape3D:
			var bounds=AABB(-door.shape.size*.5,door.shape.size).grow(.5)
			if bounds.has_point(door.to_local(pos+Vector3.UP*.9)):return true
	return false

func restrict(p,prior):
	if within(p.position) or (outside_front(prior) and !query(p.position,LIMIT).is_empty()):
		safe[p.uid]=p.position
		return
	if safe.has(p.uid) or within(prior):
		# At a sector boundary let the player run along the edge.
		if p.position.distance_squared_to(prior)<1. and p.motion.transit.active<0 and within(prior):
			for axis in [Vector3.AXIS_X,Vector3.AXIS_Z]:
				var candidate=p.position
				candidate[axis]=prior[axis]
				if within(candidate):
					p.position=candidate
					p.velocity[axis]=0.
					safe[p.uid]=candidate
					return
		p.position=safe.get(p.uid,prior)
		p.velocity=Vector3.ZERO
		p.motion.transit.active=-1

func device_at(pos):
	for d in devices:
		if d.kind=="wall" or !d.enabled or d.section not in allowed:continue
		if pos.distance_to(d.global_position)<=d.settings.reach:return d
	return null

func interact(p):
	var device=device_at(p.position)
	if device:device.use()

func tick(dt):
	for d in devices:
		if d.cooldown>0:d.cooldown=maxf(0.,d.cooldown-dt)

func pack():
	var states=[]
	for d in devices:states.append([d.on,d.health,d.revision])
	return states

func read(states):
	for i in mini(states.size(),devices.size()):devices[i].sync(states[i])
