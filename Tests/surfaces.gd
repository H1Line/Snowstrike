extends SceneTree
var failed=false
var count=0
var triangles=0
func _initialize():run.call_deferred()

func valid(mesh):
	if mesh==null or mesh.get_surface_count()==0:return false
	for i in mesh.get_surface_count():
		var a=mesh.surface_get_arrays(i)
		for j in [Mesh.ARRAY_VERTEX,Mesh.ARRAY_NORMAL,Mesh.ARRAY_TANGENT,Mesh.ARRAY_TEX_UV,Mesh.ARRAY_TEX_UV2,Mesh.ARRAY_COLOR]:
			if a[j]==null or a[j].is_empty():return false
		var uv=a[Mesh.ARRAY_TEX_UV]
		var finish=a[Mesh.ARRAY_TEX_UV2]
		for k in uv.size():
			if !uv[k].is_finite() or !finish[k].is_finite() or finish[k].x<=0. or finish[k].x>=1.:return false
		var indices=a[Mesh.ARRAY_INDEX]
		if indices==null:indices=range(uv.size())
		for j in range(0,indices.size(),3):
			var x=indices[j]
			var y=indices[j+1]
			var z=indices[j+2]
			if absf(finish[x].x-finish[y].x)>.01 or absf(finish[x].x-finish[z].x)>.01:return false
			if (uv[y]-uv[x]).cross(uv[z]-uv[x])==0.:return false
		triangles+=indices.size()/3
	return true

func run():
	for path in ["res://Maps/District/","res://Assets/models/front/","res://Assets/models/"]:
		for file in DirAccess.get_files_at(path):
			if file.get_extension() not in ["glb","res"] or file in ["skater.glb","winter.glb"]:continue
			var asset=load(path+file)
			var ok=true
			if asset is PackedScene:
				var obj=asset.instantiate()
				var pieces=obj.find_children("*","MeshInstance3D",true,false)
				ok=!pieces.is_empty()
				for piece in pieces:ok=ok and valid(piece.mesh)
				obj.free()
			else:ok=valid(asset)
			count+=1
			if !ok:
				print("FAIL surface ",path+file)
				failed=true
	if count<153:failed=true
	print("FAIL" if failed else "PASS"," assets ",count," triangles ",triangles)
	quit(1 if failed else 0)
