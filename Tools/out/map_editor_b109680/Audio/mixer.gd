extends Node
var bank={}
func _ready():
	var wind=AudioStreamPlayer.new()
	wind.stream=preload("res://Assets/audio/wind.wav")
	wind.stream.loop_mode=AudioStreamWAV.LOOP_FORWARD
	wind.volume_db=-9
	add_child(wind)
	wind.play()

func fx(key,spot=null,db=0):
	if !bank.has(key):bank[key]=load("res://Assets/audio/"+key+".wav")
	var player
	if spot==null:player=AudioStreamPlayer.new()
	else:
		player=AudioStreamPlayer3D.new()
		player.position=spot
		player.unit_size=5
		player.max_distance=38
	player.stream=bank[key]
	player.volume_db=db-6
	player.pitch_scale=randf_range(.956,1.05)
	add_child(player)
	player.finished.connect(player.queue_free)
	player.play()

func event(d):
	if d[0]=="horn":
		var level=get_parent().arena.level
		if level and !level.horn:fx("start")
	if d[0] in ["start","end"]:fx(d[0])
	if d[0]=="impact":
		fx(d[3],d[1])
		fx("kind"+str(d[2]),d[1],-6)
	if d[0]=="out":fx("land",d[1])
