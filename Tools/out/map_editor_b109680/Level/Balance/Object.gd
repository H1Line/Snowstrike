@tool
extends Resource
@export_range(0.1,12) var reach=2.25
@export_range(0,600) var cooldown=30.0
@export_range(1,180) var search_ticks=30
@export_range(1,5000) var durability=100
func is_object_config():return true
