@tool
extends "res://Level/component.gd"
@export_group("Route")
## По умолчанию используются маркеры Start и End.
@export var start:Node3D
@export var end:Node3D
@export_range(1,90) var speed=15.
@export_range(.1,8) var radius=2.
## Высота пути над обоими маркерами в метрах.
@export_range(0,20) var height=3.4
@export var both_ways=true
@export var jump_off=true
@export var grounded_only=true
## Дальность захвата видимого троса от глаз игрока в метрах.
@export_range(1,30) var grab_range=12.
func points():
	return [(start if start else $Start).global_position,(end if end else $End).global_position]

func cable():
	var wire=get_node_or_null("Wire")
	if wire:return [wire.global_position,wire.to_global(Vector3.BACK)]
	return []
