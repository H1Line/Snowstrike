extends Node
var bank={}
var last_sound={}
var variation=RandomNumberGenerator.new()
const STEPS=["step","step1","step2","step3"]
var last_step=0
var confirmation=0
var riders={}
var cable=preload("res://Assets/audio/cable.wav")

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

# Sample once per displayed state, outside network prediction and replay.
class Actions:
	var reload_slot=-1
	var pad=0.
	var dash=0
	var heals=-1
	var ready=false

	func sample(mixer,p,local,spot):
		var cooldown=p.motion.transit.cooldown
		var launch=cooldown>pad+.05
		var reloading=p.slot if p.refill>0 else -1
		if ready and p.hp>0:
			var source=null if local else spot
			if launch:mixer.fx("pad",source)
			if p.motion.dash_ticks>dash:mixer.fx("dash",source,-2)
			if p.heals<heals:mixer.fx("heal",source,-2)
			if reload_slot!=reloading:
				if reloading>=0:mixer.fx("mag_out",source)
				elif p.slot==reload_slot:mixer.fx("mag_lock",source)
		ready=p.hp>0
		pad=cooldown
		dash=p.motion.dash_ticks
		heals=p.heals
		reload_slot=reloading
		return launch

func _ready():
	variation.randomize()
	cable.loop_mode=AudioStreamWAV.LOOP_FORWARD
	cable.loop_end=roundi(cable.get_length()*cable.mix_rate)
	var wind=AudioStreamPlayer.new()
	wind.stream=preload("res://Assets/audio/wind.wav")
	wind.stream.loop_mode=AudioStreamWAV.LOOP_FORWARD
	wind.volume_db=-9
	add_child(wind)
	wind.play()

func _process(dt):
	var game=get_parent()
	var paused=game.offline_pause()
	var active=game.phase in ["lobby","play"]
	if active and confirmation>0:
		var key="headshot" if confirmation==2 else "confirm"
		if Time.get_ticks_msec()-last_sound.get(key,-1000)>=60:fx(key)
	confirmation=0
	for id in riders.keys():
		var p=game.players.get(id)
		var wheel=riders[id]
		if !active or !p or p.hp<=0 or p.motion.transit!=wheel.get_meta("transit"):
			wheel.queue_free()
			riders.erase(id)
		elif p.motion.transit.active<0:
			# A correction can briefly remove a predicted ride. A real jump or
			# arrival sets ride_delay immediately, even before the next snapshot.
			if game.net.online and !game.net.server and p.motion.transit.ride_delay<=0.:
				var off_time=wheel.get_meta("off_time",0.)+dt
				wheel.set_meta("off_time",off_time)
				if off_time<.08:continue
			# Both jumping off and reaching the far end release the carabiner.
			fx("unclip",null if id==game.view.focus else wheel.global_position)
			var fade=wheel.create_tween()
			fade.tween_property(wheel,"volume_db",-54.,.11)
			fade.tween_callback(wheel.queue_free)
			riders.erase(id)
		elif wheel.stream_paused!=paused:
			wheel.stream_paused=paused
	if !active or paused:return
	for p in game.players.values():
		if p.hp<=0 or p.motion.transit.active<0:continue
		var pos=game.view.rendered_position(p)+Vector3.UP*1.6
		var local=p.uid==game.view.focus
		if !riders.has(p.uid):
			var player=AudioStreamPlayer3D.new()
			player.stream=cable
			player.set_meta("transit",p.motion.transit)
			player.unit_size=3.
			player.max_distance=28.
			add_child(player)
			player.global_position=pos
			player.volume_db=-48.
			player.play(variation.randf_range(0.,cable.get_length()*.95))
			riders[p.uid]=player
			fx("clip",null if local else pos)
		var wheel=riders[p.uid]
		if wheel.has_meta("off_time"):wheel.remove_meta("off_time")
		wheel.global_position=pos
		wheel.panning_strength=0. if local else 1.
		var speed=clampf(p.velocity.length()/18.,0.,1.)
		var level=(-17. if local else -22.)-5.*(1.-speed)
		wheel.volume_db=lerpf(wheel.volume_db,level,1.-exp(-dt*17.))
		wheel.pitch_scale=lerpf(wheel.pitch_scale,.94+.09*speed,1.-exp(-dt*7.))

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
	elif key in ["land","snow","hit","hurt"] and variation.randi_range(0,1)==1:key+="2"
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
	player.pitch_scale=variation.randf_range(.91,1.09) if key.begins_with("gear") else variation.randf_range(.95,1.045)
	add_child(player)
	player.finished.connect(player.queue_free)
	player.play()

func event(d):
	if d[0]=="hurt":
		var local=get_parent().net.local
		if d[1]==local and Time.get_ticks_msec()-last_sound.get("hurt",-1000)>=105:
			fx("hurt")
		if d[2]==local and d[1]!=local:
			# One feedback cue per volley, with head contacts taking priority.
			confirmation=maxi(confirmation,2 if d.size()>3 and d[3] else 1)
	if d[0]=="horn":
		var level=get_parent().arena.level
		if level and !level.horn:fx("start")
	if d[0] in ["start","end"]:fx(d[0])
	if d[0]=="impact":
		fx(d[3],d[1],-3)
	if d[0]=="out":
		if d.size()>3 and d[3]==get_parent().net.local:confirmation=0
		else:fx("land",d[1])
