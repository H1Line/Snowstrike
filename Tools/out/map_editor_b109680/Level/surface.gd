@tool
extends "res://Level/component.gd"
@export_group("Surface")
@export var icy=false
@export_range(0,200) var friction=2.2
@export_range(0,250) var acceleration=56.
@export_range(0,250) var brake=168.
func _ready():
	super()
	if Engine.is_editor_hint():return
	if icy:$Body.add_to_group("ice")
	$Body.set_meta("surface",self)
