@tool
extends "res://Level/component.gd"
@export_group("Loot")
## Общий Object.tres или его отдельная копия для этого объекта.
@export var settings:Resource=preload("res://Level/Balance/Object.tres")
## Веса шести типов снега и семи предметов. Используется только у SnowPile.
@export var table:Resource=preload("res://Level/Balance/Loot.tres")
@export_enum("Обе","Атака","Оборона") var access:int=0
@export var allow_horn=true
@export var empty_model:PackedScene
@export_range(0,6) var item_id=0
@export_range(0,5) var snow_id=0
@export_range(1,200) var amount=12
var exhausted=false
func _ready():
	super()
	if Engine.is_editor_hint():return
	if empty_model:$Empty.add_child(empty_model.instantiate())
	$Empty.hide()
func update(value):
	if exhausted==value:return
	exhausted=value
	$Visual.visible=!value
	$Empty.visible=value
	if value:play()
