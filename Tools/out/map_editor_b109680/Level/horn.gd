@tool
extends "res://Level/component.gd"
@export_group("Horn")
@export var icon:Texture2D
@export var animation:Animation
func signal_use():
	triggered.emit()
	if DisplayServer.get_name()=="headless":return
	if sound:
		var player_audio=AudioStreamPlayer.new()
		player_audio.stream=sound
		add_child(player_audio)
		player_audio.finished.connect(player_audio.queue_free)
		player_audio.play()
	if animation:
		var player=AnimationPlayer.new()
		add_child(player)
		var library=AnimationLibrary.new()
		library.add_animation("use",animation)
		player.add_animation_library("",library)
		player.animation_finished.connect(func(_name):player.queue_free())
		player.play("use")
