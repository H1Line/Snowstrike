@tool
extends "res://Level/component.gd"

# A zero override leaves existing maps and custom CollisionShape3D resources intact.
@export_storage var box_override:=Vector3.ZERO
@export_group("Volume")
## Размер простой области по локальным осям в метрах. Масштаб узла не меняется.
@export_custom(PROPERTY_HINT_RANGE, "0.1,1000,0.1,or_greater,suffix:m", PROPERTY_USAGE_EDITOR)
var box_size:Vector3:
	get:
		var box=edit_box()
		return box.shape.size if box else box_override
	set(value):
		var box=edit_box()
		if !box:return
		if original_size==Vector3.ZERO:
			original_size=box.shape.size
			box.shape=box.shape.duplicate()
			box.shape.resource_local_to_scene=true
		var size=value.max(Vector3.ONE*.1)
		box.shape.size=size
		box_override=Vector3.ZERO if size==original_size else size
		if Engine.is_editor_hint():update_gizmos()
var original_size:=Vector3.ZERO

func volumes():
	return find_children("*","Area3D",true,false)

# Compound and external volumes keep their own individual editing controls.
func edit_box():
	var parts=volumes()
	if parts.size()!=1 or !parts[0] or !is_ancestor_of(parts[0]):return null
	var boxes=parts[0].find_children("*","CollisionShape3D",false,false)
	if boxes.size()!=1 or boxes[0].disabled or !(boxes[0].shape is BoxShape3D):return null
	return boxes[0]

func _validate_property(property):
	if property.name=="box_size" and !edit_box():property.usage=PROPERTY_USAGE_NONE

func _property_can_revert(property):
	return property=="box_size" and box_override!=Vector3.ZERO

func _property_get_revert(property):
	if property=="box_size":return original_size
	return null

func _ready():
	super()
	if box_override!=Vector3.ZERO:box_size=box_override
