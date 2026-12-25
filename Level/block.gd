@tool
extends StaticBody3D

## Размер блока в метрах. Видимая геометрия и коллизия меняются вместе.
@export_custom(PROPERTY_HINT_RANGE,"0.1,1000,0.1,or_greater,suffix:m")
var box_size:=Vector3(4,2,2):
	set(value):
		box_size=value.max(Vector3.ONE*.1)
		if is_node_ready():sync_box()

func edit_box():
	return get_node_or_null("Collision")

func _ready():
	sync_box()

func sync_box():
	$Collision.shape.size=box_size
	$Visual.mesh.size=box_size
	if Engine.is_editor_hint():update_gizmos()
