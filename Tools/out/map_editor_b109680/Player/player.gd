extends CharacterBody3D

var motion=preload("res://Movement/motion.gd").new()

func _ready():
	$Hull.shape=$Hull.shape.duplicate()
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
var slot=7
var kind=0
var stock=[]
var cool=0.0
var refill=0.0
var yaw=0.0
var pitch=0.0
var kills=0
var deaths=0
var wait=0.0
var shots=0
var wind_ticks=0
var released=false
const WIND_MIN=6
const WIND_MAX=48
func strength():
	return clampf(float(wind_ticks-WIND_MIN)/(WIND_MAX-WIND_MIN),0,1)

func draw_amount():
	return minf(1,wind_ticks/float(WIND_MIN))*.76+strength()*.24

func cancel_throw():
	wind_ticks=0
	released=false

# Once per authoritative physics tick. No power value comes from input.
func throw_tick(flags,snow):
	if flags&128 or hp<=0 or refill>0 or cool>0 or available()<=0:
		cancel_throw()
		return
	if slot!=7:
		cancel_throw()
		if flags&16:snow.launch(self)
		return
	if wind_ticks==0 and !(flags&16):return
	if !(flags&16):released=true
	if !released or wind_ticks<WIND_MIN:
		wind_ticks=mini(WIND_MAX,wind_ticks+1)
		return
	snow.launch(self,strength())
	cancel_throw()

var bag=[36,0,0,0,0,0]
var using_object=false
var collect=0
var pile=-1
var next_kind=0
var owned=[7]
var idle_ticks=0
var ack=0
var cmd=[0,Vector2.ZERO,0.0,0.0,0,0,0]
var queue=[]
var ping=0
var smooth=Vector3.ZERO
var rescue=0.0

func eye():
	return position+Vector3.UP*(0.98 if motion.duck else 1.57)

func spawn(at,angle):
	position=at
	using_object=false
	cancel_throw()
	yaw=angle
	pitch=0
	hp=100
	velocity=Vector3.ZERO
	smooth=Vector3.ZERO
	motion=preload("res://Movement/motion.gd").new()
	resize(false)
	effects=preload("res://StatusEffects/effects.gd").new()
	effects.apply("shield")
	if stock.is_empty():
		for item in C.items:stock.append(item.capacity)
	if bag[0]<6:
		bag[0]=6
		if slot!=7 and kind==0:stock[slot]=maxi(stock[slot],6)
	collect=0
	pile=-1
	next_kind=kind
	wait=0.0
	cool=0.0
	refill=0.0
	rescue=0.0
	cmd=[ack,Vector2.ZERO,yaw,0.0,0,slot,0]
	queue.clear()

func move_local(c):
	yaw=c[2]
	pitch=c[3]
	motion.tick(self,c,0.55 if effects.times.has("cold") else 1.0)

func reset_kit():
	owned=[7]
	slot=7
	kind=0
	next_kind=0
	bag=[36,0,0,0,0,0]
	stock.clear()

func available():
	if slot==7:return bag[kind]
	return mini(stock[slot],bag[kind])

func equip(c,_drift=-1):
	if hp<=0:return
	cool=maxf(0.,cool-1./60)
	var next=c[5]
	if slot!=next and next in owned:
		slot=next
		cancel_throw()
		refill=0.
		next_kind=kind
		cool=maxf(cool,.23)
	# 2..7 select snow, 8 (or the legacy reload bit) repeats current snow.
	var requested=c[6]-2 if c[6]>=2 and c[6]<8 else kind
	if slot==7:
		if requested!=kind and bag[requested]>0:
			cancel_throw()
			kind=requested
			next_kind=kind
		return
	# A radial selection can override an automatic refill already in progress.
	if refill>0:
		if c[6]>=2 and c[6]<8 and bag[requested]>0:next_kind=requested
		refill=maxf(0.,refill-1./60)
		if refill==0:
			kind=next_kind
			stock[slot]=C.items[slot].capacity
		return
	var empty=stock[slot]==0 and bag[kind]>0
	if empty or c[6]>=2 or c[4]&32:
		if requested<0 or requested>=bag.size() or bag[requested]<=0:return
		if requested==kind and available()>=mini(bag[kind],C.items[slot].capacity):return
		cancel_throw()
		next_kind=requested
		refill=.72+C.items[slot].capacity*.019

func pack():
	return [position,velocity,yaw,pitch,motion.pack(),hp,slot,kind,stock,refill,effects.times,kills,deaths,wait,shots,bag,owned,ack,ping,nick,team,rescue,wind_ticks,collect,pile,next_kind]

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
	collect=a[23]
	pile=a[24]
	next_kind=a[25]
