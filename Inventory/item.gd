extends Resource
@export var title:String
@export var delay:float
@export var power:int
@export var close_power:=0
@export var speed:float
@export var gravity:float
@export var count:int
@export var scatter:float
@export var capacity:int
@export var model:String

func power_at(distance:float)->int:
	if close_power<=power:return power
	return roundi(lerpf(close_power,power,smoothstep(4.,9.,distance)))
