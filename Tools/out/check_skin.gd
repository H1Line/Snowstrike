extends SceneTree
func _initialize():
	var rig=load("res://Assets/models/winter.glb").instantiate()
	root.add_child(rig)
	var m=rig.get_node("Player_Rig/Skeleton3D/Mittens")
	var a=m.mesh.surface_get_arrays(0)
	print(a[Mesh.ARRAY_VERTEX].size()," ",a[Mesh.ARRAY_BONES].size())
	for i in m.skin.get_bind_count():
		if i>=16 and i<=23:print(i," ",m.skin.get_bind_name(i)," ",m.skin.get_bind_bone(i)," ", m.skin.get_bind_pose(i).affine_inverse().origin)
	quit()
