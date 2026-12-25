@tool
extends "res://Level/volume.gd"
@export_group("Capture")
@export var required=true
@export var in_counter=true
@export var final_zone=false
## Ноль использует Capture.tres. Минус один у других параметров означает наследование.
@export_range(0,600) var seconds=0.
@export_range(-1,1,.001) var reversal=-1.
@export_range(-1,500) var reward=-1
## При пустом списке используются все дочерние Area3D.
@export var areas:Array[Area3D]=[]
@export var indicators:Array[Node3D]=[]
func volumes():
	if !areas.is_empty():return areas
	return super()
func center():
	return volumes()[0].global_position if !volumes().is_empty() else global_position
func show_claim(value):
	for item in indicators:
		if item:item.visible=value
