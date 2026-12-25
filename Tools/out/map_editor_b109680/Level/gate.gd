@tool
extends "res://Level/component.gd"
@export_group("Connection")
## Соседний сектор. Проход двусторонний только во время перехода.
@export var destination:Node3D
var other=-1
func open(value):
	visible=!value
	$Body.collision_layer=0 if value else 1
