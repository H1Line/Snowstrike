@tool
extends "res://Level/component.gd"
@export_group("Interaction")
@export var settings:Resource=preload("res://Level/Balance/Object.tres")
@export var targets:Array[Node3D]=[]
@export var initially_on=true
signal switched(on)
var level
var health=0
var cooldown=0.
var on=true
var revision=0
func reset():
	cooldown=0.
	health=settings.durability
	on=initially_on
	revision=0
	apply_state()
func apply_state():
	if kind=="wall":
		visible=health>0
		$Body.collision_layer=1 if visible else 0
	if kind=="generator":
		for obj in targets:
			if obj:obj.set_enabled(on)
func use():
	if cooldown>0 or !enabled:return
	cooldown=settings.cooldown
	on=!on
	revision+=1
	apply_state()
	switched.emit(on)
	play()
func hit_snow(amount):
	if kind=="wall" and enabled and health>0:
		health=maxi(0,health-amount)
		apply_state()
		if health==0:play()
func sync(a):
	var changed=revision!=a[2]
	var broken=health>0 and a[1]==0
	on=a[0]
	health=a[1]
	revision=a[2]
	apply_state()
	if changed:switched.emit(on)
	if changed or broken:play()
