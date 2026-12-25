extends Node
var bank={}
var last_sound={}
var variation=RandomNumberGenerator.new()
const STEPS=["step","step1","step2","step3"]
var last_step=0

# Track each actor separately. Climbing short steps can toggle the floor contact
# for a single frame, without either a takeoff or an audible fall.
class Footfalls:
	var distance=0.
	var quiet=0.
	var airborne=0.
	var fall_speed=0.
	var sliding=false
	func sample(p,dt):
		quiet=maxf(0.,quiet-dt)
		if p.hp<=0 or p.motion.transit.active>=0:
			airborne=0.
			fall_speed=0.
			sliding=false
			distance=0.
			return ""
		if !p.motion.grounded:
			sliding=false
			var takeoff=airborne==0. and p.velocity.y>5.
			airborne+=dt
			fall_speed=maxf(fall_speed,-p.velocity.y)
			if takeoff and quiet<.14:
				quiet=.22
				return "jump"
			return ""
		var landed=airborne>=.14 and fall_speed>3.5
		fall_speed=0.
		airborne=0.
		if p.motion.slide>0:
			if sliding:return ""
			sliding=true
			distance=0.
			quiet=.32
			return "slide"
		sliding=false
		if landed and quiet==0.:
			distance=0.
			quiet=.21
			return "land"
		var speed=Vector2(p.velocity.x,p.velocity.z).length()
		if speed<1.:
			distance=0.
			return ""
		distance+=speed*dt
		if distance<2.55 or quiet>0.:return ""
		distance=0.
		quiet=.225
		return "ice" if p.motion.ice else "step"

func _ready():
	variation.randomize()
	var wind=AudioStreamPlayer.new()
	wind.stream=preload("res://Assets/audio/wind.wav")
	wind.stream.loop_mode=AudioStreamWAV.LOOP_FORWARD
	wind.volume_db=-9
	add_child(wind)
	wind.play()

func fx(key,spot=null,db=0):
	# Cluster simultaneous pellet impacts instead of stacking identical transients.
	var now=Time.get_ticks_msec()
	if spot!=null:
		if now-last_sound.get(key,-1000)<45:return
		var camera=get_viewport().get_camera_3d()
		if camera and camera.global_position.distance_squared_to(spot)>38.*38.:return
	last_sound[key]=now
	if key=="step":
		last_step=(last_step+variation.randi_range(1,STEPS.size()-1))%STEPS.size()
		key=STEPS[last_step]
	if !bank.has(key):bank[key]=load("res://Assets/audio/"+key+".wav")
	var player
	if spot==null:player=AudioStreamPlayer.new()
	else:
		player=AudioStreamPlayer3D.new()
		player.position=spot
		player.unit_size=5
		player.max_distance=38
	player.stream=bank[key]
	player.volume_db=db-8
	player.pitch_scale=variation.randf_range(.95,1.045)
	add_child(player)
	player.finished.connect(player.queue_free)
	player.play()

func event(d):
	if d[0]=="horn":
		var level=get_parent().arena.level
		if level and !level.horn:fx("start")
	if d[0] in ["start","end"]:fx(d[0])
	if d[0]=="impact":
		fx(d[3],d[1],-3)
	if d[0]=="out":fx("land",d[1])
