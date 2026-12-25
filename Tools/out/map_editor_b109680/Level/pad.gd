@tool
extends "res://Level/component.gd"
@export_group("Launch")
## Локальное направление толчка.
@export var direction=Vector3.UP
@export_range(1,80) var force=14.
@export_range(0,30) var delay=1.5
@export_range(.1,10) var radius=1.2
