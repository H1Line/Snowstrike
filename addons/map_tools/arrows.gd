@tool
extends EditorNode3DGizmoPlugin

var show_bounds=true
var show_zones=true
var only_sector:Node3D
var drag={}
const AXES=[Vector3.RIGHT,Vector3.UP,Vector3.BACK]

func _init():
	create_material("direction",Color(1,.72,.12))
	create_material("boundary",Color(.05,.81,1))
	create_material("zone",Color(1,.62,.06))
	create_material("final",Color(1,.28,.59))
	create_material("block",Color(.86,.95,1))
	create_handle_material("face")

func _get_gizmo_name():return "Snowstrike"
func _has_gizmo(node):
	return node.has_method("owner_sector") or node.get_script()==preload("res://Level/block.gd")

func _redraw(gizmo):
	gizmo.clear()
	var node=gizmo.get_node_3d()
	if node is StaticBody3D:
		if gizmo.is_selected():draw_box(gizmo,node.edit_box(),"block",true)
		return
	if is_instance_valid(only_sector) and node.owner_sector()!=only_sector:return
	var start=Vector3.ZERO
	var end=Vector3.FORWARD*2.
	match node.kind:
		"zip":
			if !node.has_node("Start") or !node.has_node("End"):return
			var ends=node.points()
			start=node.to_local(ends[0]+Vector3.UP*node.height)
			end=node.to_local(ends[1]+Vector3.UP*node.height)
		"pad":end=node.to_local(node.landing.global_position) if node.landing else node.direction.normalized()*2.
		"spawn":pass
		"boundary","zone":
			if !(show_bounds if node.kind=="boundary" else show_zones):return
			var color="final" if node.kind=="zone" and node.final_zone else node.kind
			var editable=node.edit_box()
			for area in node.volumes():
				if !area:continue
				for child in area.get_children():
					if !(child is CollisionShape3D) or !child.shape or child.disabled:continue
					if child.shape is BoxShape3D:
						draw_box(gizmo,child,color,child==editable)
					else:
						var mesh=child.shape.get_debug_mesh()
						if mesh:gizmo.add_mesh(mesh,null,node.global_transform.affine_inverse()*child.global_transform)
			return
		_:return
	var d=(end-start).normalized()
	var side=d.cross(Vector3.UP)
	if side.length()<.1:side=Vector3.RIGHT
	var wing=side.normalized()*.25
	var arrow=PackedVector3Array([start,end,end,end-d*.5+wing,end,end-d*.5-wing])
	gizmo.add_lines(arrow,get_material("direction",gizmo))
	gizmo.add_collision_segments(arrow)

func draw_box(gizmo,box,color,editable):
	if !box or !(box.shape is BoxShape3D):return
	var node=gizmo.get_node_3d()
	var local=node.global_transform.affine_inverse()*box.global_transform
	var half=box.shape.size*.5
	var bounds=AABB(-half,half*2)
	var lines=PackedVector3Array()
	for i in 8:
		for bit in [1,2,4]:
			if !(i & bit):
				lines.append(local*bounds.get_endpoint(i))
				lines.append(local*bounds.get_endpoint(i+bit))
	# Keep the floor outline within reach even if the top is far above the camera.
	if color!="block" and local.basis.y.normalized().is_equal_approx(Vector3.UP):
		var y=(.05-local.origin.y)/local.basis.y.y
		if absf(y)<half.y-.05:
			var corners=[Vector3(-half.x,y,-half.z),Vector3(half.x,y,-half.z),Vector3(half.x,y,half.z),Vector3(-half.x,y,half.z)]
			for i in 4:
				lines.append(local*corners[i])
				lines.append(local*corners[(i+1)%4])
	gizmo.add_lines(lines,get_material(color,gizmo))
	# Only edges are pickable. The interior stays free for selecting geometry.
	gizmo.add_collision_segments(lines)
	if !editable or !gizmo.is_selected():return
	var handles=PackedVector3Array()
	for axis in AXES:
		handles.append(local*(axis*half))
		handles.append(local*(-axis*half))
	gizmo.add_handles(handles,get_material("face",gizmo),PackedInt32Array([0,1,2,3,4,5]))

func _get_handle_name(_gizmo,id,_secondary):
	return ["Ширина X","Высота Y","Глубина Z"][id>>1]

func _get_handle_value(gizmo,_id,_secondary):
	var node=gizmo.get_node_3d()
	return [node.transform,node.box_size]

func _begin_handle_action(gizmo,_id,_secondary):
	var node=gizmo.get_node_3d()
	var box=node.edit_box()
	drag={"start":node.transform,"size":node.box_size,"world":box.global_transform,
		"relative":node.global_transform.affine_inverse()*box.global_transform}

func _set_handle(gizmo,id,_secondary,camera,screen_pos):
	if drag.is_empty():return
	var inverse=drag.world.affine_inverse()
	var from=inverse*camera.project_ray_origin(screen_pos)
	var ray=inverse.basis*camera.project_ray_normal(screen_pos)
	var axis=AXES[id>>1]
	if absf(ray.normalized().dot(axis))>.9999:return
	# Project onto the original axis so moving the node during a drag cannot cause drift.
	var plane=Plane(ray.slide(axis).normalized(),0.)
	var hit=plane.intersects_ray(from,ray)
	if hit==null:return
	resize_face(gizmo.get_node_3d(),id,hit.dot(axis),EditorInterface.get_node_3d_translate_snap() if EditorInterface.is_node_3d_snap_enabled() else 0.)

func resize_face(node,id,coordinate,step):
	var index=id>>1
	var sign_value=1 if id%2==0 else -1
	var size=drag.size
	var previous=size[index]
	var delta=coordinate*sign_value-previous*.5
	if step>0:delta=snappedf(delta,step)
	size[index]=maxf(.1,previous+delta)
	var offset=AXES[index]*(size[index]-previous)*sign_value*.5
	node.transform=drag.start.translated_local(drag.relative.basis*offset)
	node.box_size=size

func _commit_handle(gizmo,_id,_secondary,restore,cancel):
	drag.clear()
	var node=gizmo.get_node_3d()
	if cancel:
		node.transform=restore[0]
		node.box_size=restore[1]
		return
	if node.box_size.is_equal_approx(restore[1]):
		node.transform=restore[0]
		node.box_size=restore[1]
		return
	var history=EditorInterface.get_editor_undo_redo()
	history.create_action("Размер "+str(node.name),UndoRedo.MERGE_DISABLE,node)
	history.add_do_property(node,"transform",node.transform)
	history.add_do_property(node,"box_size",node.box_size)
	history.add_undo_property(node,"transform",restore[0])
	history.add_undo_property(node,"box_size",restore[1])
	history.commit_action(false)
