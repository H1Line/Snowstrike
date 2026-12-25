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
# Read both mittens and sleeve rings from the Winter rig in bind pose.
# Transform the pair together, keeping the original UVs at the wrist seam.
const CUFF_Z=.122
const FOREARM=.424
const UPPER_ARM=.50
const ELBOW_Z=CUFF_Z+FOREARM
static func winter_arm(side,part):
	var key="Winter"+side+part
	if !library.has(key):
		var rig=preload("res://Assets/models/winter.glb").instantiate()
		var original=rig.get_node("Player_Rig/Skeleton3D/"+part)
		var source=original.mesh.surface_get_arrays(0)
		var verts=source[Mesh.ARRAY_VERTEX]
		var normal=source[Mesh.ARRAY_NORMAL]
		var uvs=source[Mesh.ARRAY_TEX_UV]
		var sign_x=1 if side=="L" else -1
		var basis=Basis(Vector3(0,0,-sign_x),Vector3(-sign_x,0,0),Vector3.UP)
		var remap={}
		if part=="Mittens":
			var pivots=[]
			for joint in JOINTS:
				for slot in original.skin.get_bind_count():
					if str(original.skin.get_bind_name(slot))!=joint+"."+side:continue
					var anchor=original.skin.get_bind_pose(slot).affine_inverse().origin
					remap[slot]=pivots.size()
					pivots.append(basis*(anchor-Vector3(sign_x*1.89,2.92,.17))*.38+Vector3.FORWARD*.029)
			library[key+"Rest"]=pivots
		var surface=SurfaceTool.new()
		surface.begin(Mesh.PRIMITIVE_TRIANGLES)
		var indices=source[Mesh.ARRAY_INDEX]
		for i in range(0,indices.size(),3):
			# The arm joins the coat below the .88 m ring.
			if minf(verts[indices[i]].x*sign_x,minf(verts[indices[i+1]].x*sign_x,verts[indices[i+2]].x*sign_x))<.87:continue
			for j in 3:
				var at=indices[i+j]
				var v=basis*(verts[at]-Vector3(sign_x*1.89,2.92,.17))*.38
				v.z-=.029
				if part=="Jacket" and side=="R":
					# Map the Winter elbow ring to the view rig, once in bind pose.
					var z=v.z
					if z>.245:v.z=lerpf(ELBOW_Z,ELBOW_Z+UPPER_ARM,inverse_lerp(.245,.3548,z))
					elif z>.141:v.z=lerpf(.141,ELBOW_Z,inverse_lerp(.141,.245,z))
					var w=smoothstep(.183,.309,z)
					surface.set_bones(PackedInt32Array([0,1,0,0]))
					surface.set_weights(PackedFloat32Array([1.-w,w,0.,0.]))
				elif part=="Jacket":
					v.z+=maxf(0.,v.z-.141)*3.1
				if part=="Mittens":
					var joints=PackedInt32Array()
					for k in 4:joints.append(remap.get(source[Mesh.ARRAY_BONES][4*at+k],0))
					surface.set_bones(joints)
					surface.set_weights(source[Mesh.ARRAY_WEIGHTS].slice(at*4,at*4+4))
				surface.set_normal(basis*normal[at])
				var uv=uvs[at]
				if part=="Mittens":
					# In first person the painted creases look like open seams.
					# Sample continuous cloth between them, retaining the cuff along V.
					uv.x=.103+.016*cos(TAU*uv.x)
				surface.set_uv(uv)
				surface.add_vertex(v)
		surface.index()
		library[key]=surface.commit()
		rig.free()
	return library[key]

static func bind_sleeve(mesh):
	var rig=Skeleton3D.new()
	rig.name="SleeveRig"
	mesh.add_child(rig)
	rig.add_bone("Forearm")
	rig.add_bone("UpperArm")
	rig.set_bone_parent(1,0)
	rig.set_bone_rest(1,Transform3D(Basis.IDENTITY,Vector3(0.,-.022,ELBOW_Z)))
	rig.reset_bone_poses()
	mesh.skin=rig.create_skin_from_rest_transforms()
	mesh.skeleton=mesh.get_path_to(rig)
	return rig

# Same joint hierarchy, pivots and skin weights as Winter, in wrist-local axes.
const JOINTS=["Forearm","Hand","Fingers","FingersTip","Thumb","ThumbTip"]
const PARENTS=[-1,0,1,2,1,4]
static func bind_hand(mitten,side):
	var skeleton=Skeleton3D.new()
	skeleton.name="Wrist"
	mitten.add_sibling(skeleton)
	var pivots=library["Winter"+side+"MittensRest"]
	for i in JOINTS.size():
		skeleton.add_bone(JOINTS[i]+"."+side)
		var parent=PARENTS[i]
		var offset=pivots[i]
		if parent>=0:
			skeleton.set_bone_parent(i,parent)
			offset-=pivots[parent]
		skeleton.set_bone_rest(i,Transform3D(Basis.IDENTITY,offset))
	skeleton.reset_bone_poses()
	mitten.skin=skeleton.create_skin_from_rest_transforms()
	mitten.skeleton=mitten.get_path_to(skeleton)
	return skeleton
