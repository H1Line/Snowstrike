extends CharacterBody3D

var motion=preload("res://Movement/motion.gd").new()

func _ready():
	$Hull.shape=$Hull.shape.duplicate()
	add_to_group("snow_targets")
	wall_min_slide_angle=0.
	floor_snap_length=0.34
	floor_constant_speed=true

func resize(small):
	var height=1.12 if small else 1.8
	$Hull.shape.height=height
	$Hull.position.y=height/2.0
const C=preload("res://Inventory/catalog.gd")
var effects=preload("res://StatusEffects/effects.gd").new()
var uid:int
var nick:String
var team:int
var hp=100
const HEAL=2048
const HEAL_CHARGES=10
const HEAL_TICKS=5*60
const RECOVERY_TICKS=3*60
var recovery_left=0
var recovery_fraction=0.
var heals=HEAL_CHARGES
var heal_ticks=0
var slot=7
var kind=0
var hand_kind=0
var ammo_kind=0
var guided_kind=0
var warp=0
var stock=[]
var charges=0
var cool=0.0
var refill=0.0
var yaw=0.0
var pitch=0.0
var kills=0
var deaths=0
var wait=0.0
var shots=0
var wind_ticks=0
var rocket_held=false
const TAP=256 # A press and release between two physics ticks.
const WIND_MIN=6
const WIND_MAX=48
func strength():
	return clampf(float(wind_ticks-WIND_MIN)/(WIND_MAX-WIND_MIN),0,1)

func draw_amount():
	return minf(1,wind_ticks/float(WIND_MIN))*.76+strength()*.24

func cancel_throw():
	wind_ticks=0

# Once per authoritative physics tick. No power value comes from input.
func throw_tick(flags,snow):
	var held=rocket_held
	rocket_held=slot==C.ROCKET and (flags&16)!=0 and !(flags&TAP)
	if held and rocket_held:return
	if flags&128 or hp<=0 or refill>0 or cool>0 or available()<=0:
		cancel_throw()
		return
	if !C.throwable(slot):
		cancel_throw()
		if flags&16:snow.launch(self)
		return
	if flags&16 and !(flags&TAP):
		wind_ticks=mini(WIND_MAX,wind_ticks+1)
		return
	if wind_ticks==0 and !(flags&TAP):return
	snow.launch(self,strength())
	cancel_throw()

var bag=[]
var using_object=false
var outside_ticks=0
var next_kind=0
var owned=[7,C.ICICLE]
var guns=[]
var kinds=[]
const Career=preload("res://Inventory/career.gd")
var idle_ticks=0
var ack=0
var cmd=[0,Vector2.ZERO,0.0,0.0,0,0,0]
var queue=[]
var ping=0
var smooth=Vector3.ZERO
var history=[]
var remote_lead=Vector3.ZERO
var remote_snapshots=[]
var remote_render_tick=-1.0
var remote_render_position=Vector3.ZERO
var remote_render_yaw=0.0
var remote_render_pitch=0.0
var remote_render_velocity=Vector3.ZERO
var rescue=0.0

func _init():
	bag.resize(C.FRAG+1)
	bag.fill(0)

func push_remote_state(server_tick,delay_ticks,reset=false):
	if reset:
		remote_snapshots.clear()
		remote_render_tick=float(server_tick)-delay_ticks
		remote_render_position=position
		remote_render_yaw=yaw
		remote_render_pitch=pitch
		remote_render_velocity=velocity
	if !remote_snapshots.is_empty() and server_tick<=remote_snapshots.back()[0]:return
	remote_snapshots.append([float(server_tick),position,yaw,pitch,velocity])
	while remote_snapshots.size()>24:remote_snapshots.pop_front()

func targets():
	var match_node=get_parent()
	if match_node.has_method("room_for"):return match_node.players.values()
	var arena_world=get_world_3d()
	return get_tree().get_nodes_in_group("snow_targets").filter(func(other):return other.get_world_3d()==arena_world)

func eye():
	return position+Vector3.UP*(0.98 if motion.duck else 1.57)

func spawn(at,angle):
	position=at
	history.clear()
	remote_snapshots.clear()
	remote_render_tick=-1.0
	rocket_held=false
	remote_lead=Vector3.ZERO
	using_object=false
	outside_ticks=0
	cancel_throw()
	yaw=angle
	pitch=0
	hp=100
	heals=HEAL_CHARGES
	heal_ticks=0
	stop_recovery()
	velocity=Vector3.ZERO
	smooth=Vector3.ZERO
	motion=preload("res://Movement/motion.gd").new()
	resize(false)
	effects=preload("res://StatusEffects/effects.gd").new()
	effects.apply("shield")
	if stock.is_empty():
		for item in C.items:stock.append(item.capacity)
	next_kind=kind
	wait=0.0
	cool=0.0
	refill=0.0
	rescue=0.0
	cmd=[ack,Vector2.ZERO,yaw,0.0,0,slot,0]
	queue.clear()
	idle_ticks=0

func move_local(c):
	yaw=c[2]
	pitch=c[3]
	motion.tick(self,c,0.55 if effects.times.has("cold") else 1.0)

func configure(kit):
	if kit is Array and kit.size()==2:
		guns=C.loadout(kit[0])
		kinds=Career.snow_ids(kit[1]).slice(0,C.WHEEL_SIZE-1)
	reset_kit()

func reset_kit():
	owned=C.equipped(guns)
	charges=C.LIMIT.get(C.at_slot(guns,5),0)
	slot=7
	kind=0
	next_kind=0
	hand_kind=0
	ammo_kind=0
	guided_kind=0
	bag.fill(0)
	for k in kinds:bag[k]=Career.SUPPLY[k]
	stock.clear()

func has_snow(k):
	return k==0 or (k in Career.SPECIAL and bag[k]>0)

func choices():
	return kinds.filter(func(k):return C.accepts(slot,k))

func select_ammo(k):
	kind=k
	next_kind=k
	if slot==7:hand_kind=k
	if C.accepts(0,k):
		ammo_kind=k
		guided_kind=k
	elif k==C.STONE:
		guided_kind=k

func switch_to(next):
	slot=next
	cancel_throw()
	refill=0.
	if slot==7:kind=hand_kind
	elif slot==C.ICICLE or slot in C.SPECIAL_AMMO:kind=0
	elif slot==C.GUIDED:kind=guided_kind
	else:kind=ammo_kind
	if !has_snow(kind):
		kind=ammo_kind if slot==C.GUIDED and has_snow(ammo_kind) else 0
		if slot==7:hand_kind=kind
	next_kind=kind

func available():
	if slot==C.ICICLE:return INF
	if slot in C.SPECIAL_AMMO:return charges
	if kind==0:return INF if slot==7 else stock[slot]
	if slot==7:return bag[kind]
	return mini(stock[slot],bag[kind])

func begin_recovery():
	if hp<=0 or hp>=100 or recovery_left>0:return false
	recovery_left=RECOVERY_TICKS
	recovery_fraction=0.
	return true

func stop_recovery():
	recovery_left=0
	recovery_fraction=0.

func recover():
	if hp<=0 or hp>=100:
		stop_recovery()
		return
	if recovery_left==1:
		hp=100
		stop_recovery()
		return
	# Distribute missing HP over the remaining part of t². Damage is applied
	# normally, then the remaining ticks adapt without an instant jump.
	var t=RECOVERY_TICKS-recovery_left
	var weight=float(2*t+1)/(RECOVERY_TICKS*RECOVERY_TICKS-t*t)
	recovery_fraction+=(100.-hp-recovery_fraction)*weight
	var gain=floori(recovery_fraction+.000001)
	hp+=gain
	recovery_fraction-=gain
	recovery_left-=1

func equip(c):
	if hp<=0:return
	heal_ticks=maxi(0,heal_ticks-1)
	if recovery_left>0:recover()
	if c[4]&HEAL and heal_ticks==0 and heals>0 and begin_recovery():
		heals-=1
		heal_ticks=HEAL_TICKS
	cool=maxf(0.,cool-1./60)
	var next=c[5]
	if slot!=next and next in owned:
		switch_to(next)
		cool=maxf(cool,.23)
	if slot==C.ICICLE or slot in C.SPECIAL_AMMO:return
	var selecting=c[6]>=2 and c[6]!=C.RELOAD
	var requested=c[6]-(3 if c[6]>C.RELOAD else 2) if selecting else kind
	if selecting and (!C.accepts(slot,requested) or !has_snow(requested)):
		requested=kind
		selecting=false
	if slot==7:
		if !has_snow(requested):
			# Running out of grenades must not replace the last gun ammunition.
			cancel_throw()
			hand_kind=0
			kind=0
			next_kind=0
		elif selecting:
			if requested!=kind:cancel_throw()
			select_ammo(requested)
		return
	# A radial selection can override an automatic refill already in progress.
	if refill>0:
		if selecting:next_kind=requested
		refill=maxf(0.,refill-1./60)
		if refill==0:
			select_ammo(next_kind)
			stock[slot]=C.items[slot].capacity
		return
	var empty=stock[slot]==0 or !has_snow(kind)
	if !has_snow(requested):requested=kind if has_snow(kind) else 0
	if empty or selecting or c[6]==C.RELOAD or c[4]&32:
		var full=C.items[slot].capacity
		if requested==kind and available()>=(full if kind==0 else mini(bag[kind],full)):return
		cancel_throw()
		next_kind=requested
		refill=.72+C.items[slot].capacity*.019

func pack():
	return [position,velocity,yaw,pitch,motion.pack(),hp,slot,kind,stock,refill,effects.times,kills,deaths,wait,shots,bag,owned,ack,ping,nick,team,rescue,wind_ticks,next_kind,kinds,cool,heals,heal_ticks,charges,hand_kind,ammo_kind,guided_kind,warp,recovery_left,recovery_fraction]

func receive(a):
	position=a[0]
	velocity=a[1]
	yaw=a[2]
	pitch=a[3]
	if motion.duck!=a[4][1]:
		resize(a[4][1])
	motion.restore(a[4])
	hp=a[5]
	slot=a[6]
	kind=a[7]
	stock=a[8]
	refill=a[9]
	effects.times=a[10]
	kills=a[11]
	deaths=a[12]
	wait=a[13]
	shots=a[14]
	bag=a[15]
	owned=a[16]
	ack=a[17]
	ping=a[18]
	nick=a[19]
	team=a[20]
	rescue=a[21]
	wind_ticks=a[22]
	next_kind=a[23]
	kinds=a[24]
	cool=a[25]
	heals=a[26]
	heal_ticks=a[27]
	charges=a[28]
	hand_kind=a[29]
	ammo_kind=a[30]
	guided_kind=a[31]
	warp=a[32]
	recovery_left=a[33] if a.size()>33 else 0
	recovery_fraction=a[34] if a.size()>34 else 0.
