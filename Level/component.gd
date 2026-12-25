@tool
extends Node3D
## Оставьте пустым для автоматического идентификатора по пути.
@export var key:String=""
@export var title:String=""
## Необязательно для дочернего узла сектора.
@export var sector:Node3D:
	set(value):
		sector=value
		if Engine.is_editor_hint():update_configuration_warnings()
@export_group("Visual")
## Содержимое Visual заменяется при старте. Корневой узел и коллизии сохраняются.
@export var model:PackedScene
@export var sound:AudioStream
@export var effects:PackedScene
signal triggered
var enabled=true
var section=-1
@export_storage var kind=""
func label():
	return title if title!="" else str(name)
func owner_sector():
	if sector:return sector
	var n=get_parent()
	while n:
		if n.has_method("is_section"):return n
		n=n.get_parent()
	return null
func _get_configuration_warnings():
	if !owner_sector() and kind!="horn" and owner!=null:return ["Назначьте Sector или перенесите узел под сектор."]
	return []
func _process(_delta):
	if Engine.is_editor_hint() and Engine.get_process_frames()%20==0 and kind in ["zip","pad","zone","boundary"]:update_gizmos()
func _ready():
	if Engine.is_editor_hint():return
	set_process(false)
	if model and has_node("Visual"):
		var v=$Visual
		for child in v.get_children():child.free()
		v.add_child(model.instantiate())
func set_enabled(value):
	enabled=value
	visible=value
func play():
	triggered.emit()
	if DisplayServer.get_name()=="headless":return
	if sound:
		var audio=AudioStreamPlayer3D.new()
		audio.stream=sound
		add_child(audio)
		audio.finished.connect(audio.queue_free)
		audio.play()
	if effects:
		var fx=effects.instantiate()
		add_child(fx)
		get_tree().create_timer(5.).timeout.connect(fx.queue_free)
