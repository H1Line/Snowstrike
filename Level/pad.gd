@tool
extends "res://Level/component.gd"
@export_group("Launch")
## Необязательная цель для точной посадки. Без неё действуют Direction и Force.
@export var landing:Marker3D
## Локальное направление толчка.
@export var direction=Vector3.UP
@export_range(1,80) var force=14.
@export_range(0,30) var delay=1.5
@export_range(.1,10) var radius=1.2

func launch_velocity(from:Vector3,gravity:float,step:float,cap:float)->Vector3:
	if !landing:return (global_basis*direction).normalized()*force
	var delta=landing.global_position-from
	var flat=Vector2(delta.x,delta.z).length()
	var apex=maxf(0.,delta.y)+3.6
	var duration=sqrt(2.*apex/gravity)+sqrt(2.*(apex-delta.y)/gravity)
	duration=ceilf(maxf(duration,flat/cap)/step)*step
	# Motion subtracts gravity before each physics step, including takeoff.
	return delta/duration+Vector3.UP*(gravity*(duration+step)*.5)
