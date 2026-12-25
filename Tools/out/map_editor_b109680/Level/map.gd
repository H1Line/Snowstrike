@tool
extends Node3D
const Component=preload("res://Level/component.gd")
const ZONE=256
const LIMIT=512
@export var title="Техническая карта"
@export var horn:Node3D
var sections=[]
var gates=[]
var piles=[]
var devices=[]
var pads=[]
var lines=[]
var allowed=[]
var area_index={}
var safe={}
var legacy
var errors=[]
var signature=""
var active=-1
var old=-1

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
	piles=[]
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
			"pile","item","snow":
				piles.append(n)
				if !n.settings or !n.settings.has_method("is_object_config"):errors.append(str(n.name)+" — нет Object.tres")
				if n.kind=="pile" and (!n.table or !n.table.has_method("valid_table") or !n.table.valid_table()):
					errors.append(str(n.name)+" — проверьте Loot.tres")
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
					if !target or !is_ancestor_of(target) or !(target is Component) or target.kind not in ["pad","zip","pile","snow","item","use","plow"]:errors.append(str(n.name)+" — неверная цель")
	for i in sections.size():
		var s=sections[i]
		var prefix=s.label()+" — "
		if s.final_sector!=(i==sections.size()-1):errors.append(prefix+"финальным должен быть только последний сектор")
		if s.starts[0].is_empty() or s.starts[1].is_empty():errors.append(prefix+"нужны точки появления обеих команд")
		if s.boundaries.is_empty():errors.append(prefix+"нет границы")
		if !s.zones.any(func(z):return z.required):errors.append(prefix+"нет обязательной территории")
		if s.zones.filter(func(z):return z.final_zone).size()!=int(s.final_sector) or s.zones.any(func(z):return z.final_zone and !z.required):
			errors.append(prefix+"проверьте финальную территорию")
		if !legacy and i>0 and !gates.any(func(g):return mini(g.section,g.other)==i-1 and maxi(g.section,g.other)==i):
			errors.append(prefix+"нет прохода к предыдущему сектору")
	signature=str(layout).sha256_text()
	return errors

func reset():
	safe.clear()
	for d in devices:d.reset()
	if horn:horn.hide()
	for s in sections:
		for z in s.zones:z.show_claim(false)

func activate(index,previous):
	if active==index and old==previous:return
	active=index
	old=previous
	allowed=[active]
	if previous>=0:allowed.append(previous)
	safe.clear()
	for gate in gates:gate.open(gate.section in allowed and gate.other in allowed)
	if legacy:legacy.transition_gate(mini(index,previous) if previous>=0 else -1)

func query(pos,mask):
	var q=PhysicsPointQueryParameters3D.new()
	q.position=pos+Vector3.UP*.65
	q.collision_mask=mask
	q.collide_with_bodies=false
	q.collide_with_areas=true
	var found={}
	for hit in get_world_3d().direct_space_state.intersect_point(q,maxi(32,area_index.size()*4)):
		var n=area_index.get(hit.collider)
		if n and n.section in allowed:found[n]=true
	return found

func occupied(pos):
	var out=[]
	for z in query(pos,ZONE):
		if z.section==active:out.append(sections[active].zones.find(z))
	return out

func within(pos):
	return !query(pos,LIMIT).is_empty()

func restrict(p,prior):
	if within(p.position):
		safe[p.uid]=p.position
		return
	if safe.has(p.uid) or within(prior):
		p.position=safe.get(p.uid,prior)
		p.velocity=Vector3.ZERO
		p.motion.transit.active=-1

func recover(players,assault):
	for p in players.values():
		if p.hp<=0 or within(p.position):continue
		var marker=assault.spawn_marker(p.team,absi(p.uid))
		p.position=marker.global_position
		safe[p.uid]=p.position
		p.velocity=Vector3.ZERO
		p.motion.transit.active=-1
		p.smooth=Vector3.ZERO

func interact(p):
	for d in devices:
		if d.kind=="wall" or !d.enabled or d.section not in allowed:continue
		if p.position.distance_to(d.global_position)<=d.settings.reach:
			d.use()
			return

func tick(dt):
	for d in devices:
		if d.cooldown>0:d.cooldown=maxf(0.,d.cooldown-dt)

func pack():
	var states=[]
	for d in devices:states.append([d.on,d.health,d.revision])
	return states

func read(states):
	for i in mini(states.size(),devices.size()):devices[i].sync(states[i])
