extends SceneTree
func _initialize():
	var rig=preload("res://Assets/models/winter.glb").instantiate()
	var m=rig.get_node("Player_Rig/Skeleton3D/Jacket")
	var a=m.mesh.surface_get_arrays(0)
	var rings={}
	for i in a[Mesh.ARRAY_VERTEX].size():
		var v=a[Mesh.ARRAY_VERTEX][i]
		if v.x>-.87:continue
		var k=roundi(-v.x*100)
		if !rings.has(k):rings[k]=[]
		rings[k].append(v)
	var keys=rings.keys()
	keys.sort()
	for k in keys:
		print(k," ",rings[k].size()," ",rings[k][0])
	for i in m.skin.get_bind_count():
		print(m.skin.get_bind_name(i)," ",m.skin.get_bind_pose(i).affine_inverse().origin)
	rig.free()
	quit()
