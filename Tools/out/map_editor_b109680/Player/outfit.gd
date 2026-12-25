extends RefCounted
# Mesh-only swaps. No bodies, scripts, attachment transforms or player data.
const Kit=preload("res://Assets/kit.gd")
const slots={
	"hat":["Hat"],"hair":["Hair"],"accessory":["Scarf"],
	"jacket":["Coat","ArmL","ArmR","CuffL","CuffR"],
	"pants":["ThighL","ThighR","ShinL","ShinR"],
	"boots":["BootL","BootR"],"mittens":["PalmL","PalmR"]
}
static var library={}
static func assemble(parent,team,first_person=false,cosmetics={}):
	if library.is_empty():
		var source=preload("res://Assets/models/skater.glb").instantiate()
		for part in source.find_children("*","MeshInstance3D",true,false):
			library[str(part.name)]=part.mesh
		source.free()
	var parts={}
	for key in library:
		if first_person and key.trim_suffix("L").trim_suffix("R") not in ["Palm","Cuff","Arm"]:continue
		var m=MeshInstance3D.new()
		m.name=key
		m.mesh=library[key]
		m.material_override=Kit.costume(team,first_person)
		if first_person:m.cast_shadow=GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
		parent.add_child(m)
		parts[key]=m
	for slot in cosmetics:
		if !slots.has(slot):continue
		for key in slots[slot]:
			var replacement=cosmetics[slot].get(key)
			if parts.has(key) and replacement is Mesh:parts[key].mesh=replacement
	return parts