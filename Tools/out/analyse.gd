extends SceneTree
func _initialize():run.call_deferred()
func nearest(p,a,b,c):
	var normal=(b-a).cross(c-a).normalized()
	var q=p-normal*normal.dot(p-a)
	var pts=[a,b,c,a]
	var closest=a
	var inside=true
	for i in 3:
		if (pts[i+1]-pts[i]).cross(q-pts[i]).dot(normal)<0.:inside=false
		var test=Geometry3D.get_closest_point_to_segment(p,pts[i],pts[i+1])
		if test.distance_squared_to(p)<closest.distance_squared_to(p):closest=test
	return q if inside and normal.length_squared()>.5 else closest

func contact(h,center):
	var m=h.right.get_node("Mittens")
	var a=m.mesh.surface_get_arrays(0)
	var poses=[]
	for j in 6:poses.append(h.grasp.get_bone_global_pose(j)*m.skin.get_bind_pose(j))
	var pts=[]
	var groups=[]
	for i in a[Mesh.ARRAY_VERTEX].size():
		var v=Vector3.ZERO
		var group=0
		var weight=0.
		for k in range(4*i,4*i+4):
			var bone=a[Mesh.ARRAY_BONES][k]
			var w=a[Mesh.ARRAY_WEIGHTS][k]
			v+=(poses[bone]*a[Mesh.ARRAY_VERTEX][i])*w
			if w>weight:
				group=bone
				weight=w
		pts.append(v)
		groups.append(group)
	var indices=a[Mesh.ARRAY_INDEX]
	var gaps=[999,999,999,999,999,999]
	for j in range(0,indices.size(),3):
		var x=indices[j]
		var y=indices[j+1]
		var z=indices[j+2]
		var g=maxi(groups[x],maxi(groups[y],groups[z]))
		var closest=nearest(center,pts[x],pts[y],pts[z])
		gaps[g]=minf(gaps[g],center.distance_to(closest)*1000.)
	return gaps
func run():
	var h=load("res://Player/hands.gd").new()
	var p=load("res://Player/player.tscn").instantiate()
	root.add_child(p)
	p.spawn(Vector3.ZERO,0.)
	root.add_child(h)
	h.update(p,1.,0.,false,false,Vector2.ZERO,0.)
	var radius=0.
	for v in h.item.find_children("*","MeshInstance3D",true,false)[0].mesh.surface_get_arrays(0)[Mesh.ARRAY_VERTEX]:radius=maxf(radius,v.length()*.81)
	print("radius ",radius)
	for i in range(0,13):
		h.close_grip(1.)
		h.grasp.set_bone_pose_rotation(4,Quaternion(Vector3.BACK,.42+i*.045)*Quaternion(Vector3.RIGHT,.10))
		h.grasp.set_bone_pose_rotation(5,Quaternion(Vector3.BACK,1.26))
		h.grasp.set_bone_pose_scale(4,Vector3(1.,1.43,1.))
		print(i," ",contact(h,h.grasp.get_bone_global_pose(1)*h.PALM_CENTER)[5])
	quit()
