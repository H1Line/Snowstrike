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

func contact(h):
	var center=h.right.transform.affine_inverse()*h.item.position
	var orb=h.item.find_children("*","MeshInstance3D",true,false)[0]
	var vertices=[]
	for v in orb.mesh.surface_get_arrays(0)[Mesh.ARRAY_VERTEX]:
		var point=h.right.basis.inverse()*h.item.basis*(orb.transform*v)
		if !vertices.has(point):vertices.append(point)
	var m=h.right.get_node("Mittens")
	var a=m.mesh.surface_get_arrays(0)
	var poses=[]
	for j in 6:poses.append(h.grasp.get_bone_global_pose(j)*m.skin.get_bind_pose(j))
	var pts=[]
	var groups=[]
	var palm=h.grasp.get_bone_global_pose(1).orthonormalized()
	var reach=[-INF,-INF,-INF,-INF,-INF,-INF]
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
		# A contact alone can leave the tips behind the ball. Measure wrap along the palm normal.
		reach[group]=maxf(reach[group],(center-v).dot(palm.basis.x))
	var indices=a[Mesh.ARRAY_INDEX]
	var gaps=[999,999,999,999,999,999]
	var bound=1.
	for j in range(0,indices.size(),3):
		var x=indices[j]
		var y=indices[j+1]
		var z=indices[j+2]
		var g=maxi(groups[x],maxi(groups[y],groups[z]))
		var closest=nearest(center,pts[x],pts[y],pts[z])
		# The smallest projection of the glove against the ball bounds
		# compression from above, even between the vertices of a facet.
		var axis=(closest-center).normalized()
		var distance=center.distance_to(closest)
		if distance>.105:continue
		for vertex in vertices:
			var separation=distance-axis.dot(vertex)
			bound=minf(bound,separation)
			gaps[g]=minf(gaps[g],separation*1000.)
	print("pad clearances (mm) ",gaps)
	print("finger and thumb reach (mm) ",Vector2(reach[3],reach[5])*1000.)
	# Allow the padded mitten to compress by up to a quarter of the ball radius.
	return bound>=-.022 and gaps[1]<-16. and gaps[3]<-16. and gaps[5]<-16. and reach[3]>-.005 and reach[5]>.01

func run():
	var h=load("res://Player/hands.gd").new()
	var p=load("res://Player/player.tscn").instantiate()
	root.add_child(p)
	p.spawn(Vector3.ZERO,0.)
	root.add_child(h)
	h.update(p,1.,0.,false,false,Vector2.ZERO,0.)
	var failed=false
	for kind in [0,1,3,4,5]:
		p.kind=kind
		p.bag[kind]=1
		p.wind_ticks=0
		h.update(p,1.,0.,false,false,Vector2.ZERO,0.)
		var axis=h.item.position-h.right.global_transform*h.grasp.get_bone_global_pose(1).origin
		if axis.x>=0. or axis.y<=0. or h.right.basis.determinant()<.99:failed=true
		if !contact(h):failed=true
		p.wind_ticks=48
		h.update(p,.25,0.,false,false,Vector2.ZERO,0.)
		if !contact(h):failed=true
		var raised=(h.right.transform*h.grasp.get_bone_global_pose(1)).orthonormalized()
		var finger_axis=-h.right.basis.z
		var normal=-raised.basis.x
		var offset=h.item.position-raised.origin
		var sleeve=h.right.get_node("Jacket")
		var bend=rad_to_deg(finger_axis.angle_to(-(h.right.basis*sleeve.basis.z)))
		print("bend ",bend," normal ",normal," delta ",offset)
		if bend>20.1 or finger_axis.y<.8 or normal.y<0. or normal.z>-.6:failed=true
		if absf(rad_to_deg(atan2(-normal.x,-normal.z))-45.)>1.:failed=true
		if offset.z>-.093 or offset.y<.10:failed=true
		var points=sleeve.mesh.surface_get_arrays(0)[Mesh.ARRAY_VERTEX]
		var far_end=sleeve.mesh.get_aabb().end.z
		for point in points:
			if point.z<far_end-.001:continue
			var tip=h.right.transform*sleeve.transform*h.arm.get_bone_global_pose(1)*sleeve.skin.get_bind_pose(1)*point
			if tip.z<0. and tip.y>tip.z*.75 and absf(tip.x)<-tip.z/.75:failed=true
		var highest=h.right.position.y
		h.update(p,.016,0.,true,false,Vector2.ZERO,0.)
		for frame in 11:h.update(p,.016,0.,false,false,Vector2.ZERO,0.)
		if h.right.position.y>highest-.3 or -h.right.basis.x.y>-.75:failed=true
		if h.item.visible:failed=true
	# A tap must start from the displayed pose. Verify rigid bone lengths
	# throughout release and recovery for taps and charged throws.
	for ticks in range(p.WIND_MAX+1):
		p.wind_ticks=0
		h.update(p,1.,0.,false,false,Vector2.ZERO,0.)
		for tick in ticks:
			p.wind_ticks=tick+1
			h.update(p,1./60.,0.,false,false,Vector2.ZERO,0.)
			if !arm_valid(h):failed=true
		var before=h.right.position
		p.wind_ticks=0
		for frame in 30:
			h.update(p,1./60.,0.,frame==0,false,Vector2.ZERO,0.)
			if frame==0 and before.distance_to(h.right.position)>.05:failed=true
			if !arm_valid(h):failed=true
	print("FAIL contact" if failed else "PASS contact")
	quit(1 if failed else 0)

func arm_valid(h):
	var pose=h.right.transform*h.sleeve.transform
	var wrist=h.right.transform*h.CUFF
	var elbow=pose*h.arm.get_bone_global_pose(1)
	var shoulder=elbow*(Vector3.BACK*h.Outfit.UPPER_ARM)
	if shoulder.distance_to(h.SHOULDER)>.0001:return false
	if absf(wrist.distance_to(elbow.origin)-h.Outfit.FOREARM)>.0001:return false
	if pose.basis.z.angle_to(h.right.basis.z)>deg_to_rad(20.1):return false
	if elbow.origin.x<maxf(wrist.x,shoulder.x):return false
	# Same fixed viewmodel projection as wardrobe.gdshader.
	return maxf(elbow.origin.x*.75,-elbow.origin.y*1.33333)>-elbow.origin.z
