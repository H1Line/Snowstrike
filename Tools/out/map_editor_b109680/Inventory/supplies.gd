extends RefCounted
const C=preload("res://Inventory/catalog.gd")
const HOLD=30
const DELAYS=[15.,30.,60.]
var types=[]
var timers=[]
var drops={}
var models=[]
var props={}
var arena
var assault

func setup(a):
	arena=a
	types.clear()
	models.clear()
	for i in a.drifts.size():
		# Fixed ordinary sources around both camps. Contents hidden until collection.
		var type=[0,1,1,2,0,1,1,2,1,2,1,0,2,1,0,2,1,2,1,0][i%20]
		if a.index!=4:type=[0,1,2,1,0,2][i%6]
		types.append(type)
		if a.visual and !a.drift_models.is_empty():models.append(a.drift_models[i])
	reset()

func reset():
	timers.resize(types.size())
	timers.fill(0.)
	drops.clear()
	for m in props.values():
		if is_instance_valid(m):m.queue_free()
	props.clear()

func tick(dt):
	for i in timers.size():timers[i]=maxf(0.,timers[i]-dt)

func interact(p,held):
	if !held:
		p.collect=0
		p.pile=-1
		return false
	if p.collect<0:return false
	var i=arena.drift_at(p.position)
	if i<0 or (timers[i]>0 and !drops.has(i)):
		p.collect=0
		p.pile=-1
		return false
	var node=arena.level.piles[i] if arena.level and !arena.front else null
	if node and node.access!=0 and node.access!=p.team+1:
		p.collect=0
		p.pile=-1
		return false
	if node and node.kind=="item" and !drops.has(i):
		drops[i]=node.item_id
	if p.pile!=i:
		p.pile=i
		p.collect=0
	if drops.has(i):
		if p.collect>0:
			p.collect=-1
			return false
		var id=drops[i]
		if id in p.owned:return false
		if p.owned.size()<3:
			p.owned.append(id)
			drops.erase(i)
		elif p.slot!=7:
			drops[i]=p.slot
			p.owned[p.owned.find(p.slot)]=id
			p.slot=7
			p.refill=0.
			p.next_kind=p.kind
		else:return false
		if node and node.kind=="item":timers[i]=node.settings.cooldown
		p.collect=-1
		return true
	p.collect+=1
	if p.collect<(node.settings.search_ticks if node and node.kind=="pile" else (1 if node else HOLD)):return false
	p.collect=-1
	if node:
		timers[i]=node.settings.cooldown
		if node.kind=="snow":
			p.bag[node.snow_id]+=node.amount
			return true
		if node.allow_horn and assault.search(p):return true
		var result=node.table.roll()
		if result>=6:drops[i]=result-6
		elif result>=0:p.bag[result]+=node.table.amount
		return true
	if assault and assault.search(p):
		timers[i]=DELAYS[types[i]]
		return true
	var type=types[i]
	timers[i]=DELAYS[type]
	if type==2:
		drops[i]=randi_range(0,6)
	else:
		var kind=0 if type==0 else randi_range(1,5)
		p.bag[kind]+=24 if type==0 else 12
	return true

func pack():
	return [timers,drops]
func read(data):
	timers=data[0]
	drops=data[1]

func draw():
	if arena.level and !arena.front:
		for i in timers.size():arena.level.piles[i].update(timers[i]>0)
	for i in models.size():
		var m=models[i]
		var restore=1.-clampf(timers[i]/DELAYS[types[i]],0.,1.)
		m.scale.y=1. if timers[i]<=0 else .15+.57*maxf(0.,restore-.25)
	for i in props.keys():
		if !drops.has(i) or props[i].get_meta("id")!=drops[i]:
			props[i].queue_free()
			props.erase(i)
	for i in drops:
		if !props.has(i):
			var node=arena.Kit.model(C.items[drops[i]].model,arena,arena.drifts[i]+Vector3(.58,.27,0),PI*.5)
			node.set_meta("id",drops[i])
			props[i]=node
