extends SceneTree
# Bake Blender triangles into native meshes. A single shared shader shades the palette.
func _initialize():
	var directory="res://Tools/out/district/"
	for file in DirAccess.get_files_at(directory):
		if !file.ends_with(".surface"):continue
		if OS.get_cmdline_user_args().has("--access") and file.get_basename() not in ["FireEscape","PloughBank","ServiceDeck","SchoolMains","CourtMains","Slide340","Slide716","ReturnBend"]:continue
		if OS.get_cmdline_user_args().has("--landings") and file.get_basename() not in ["WallLanding","HeatExchange"]:continue
		var bytes=FileAccess.get_file_as_bytes(directory+file)
		var vertices=PackedVector3Array()
		var normals=PackedVector3Array()
		var colors=PackedColorArray()
		var uv=PackedVector2Array()
		var finish=PackedVector2Array()
		for i in range(0,bytes.size(),44):
			vertices.append(Vector3(bytes.decode_float(i),bytes.decode_float(i+4),bytes.decode_float(i+8)))
			normals.append(Vector3(bytes.decode_float(i+12),bytes.decode_float(i+16),bytes.decode_float(i+20)))
			uv.append(Vector2(bytes.decode_float(i+24),bytes.decode_float(i+28)))
			finish.append(Vector2(bytes.decode_float(i+32),bytes.decode_float(i+36)))
			colors.append(Color8(bytes[i+40],bytes[i+41],bytes[i+42],bytes[i+43]))
		var arrays=[]
		arrays.resize(Mesh.ARRAY_MAX)
		arrays[Mesh.ARRAY_VERTEX]=vertices
		arrays[Mesh.ARRAY_NORMAL]=normals
		arrays[Mesh.ARRAY_COLOR]=colors
		arrays[Mesh.ARRAY_TEX_UV]=uv
		arrays[Mesh.ARRAY_TEX_UV2]=finish
		var raw=ArrayMesh.new()
		raw.add_surface_from_arrays(Mesh.PRIMITIVE_TRIANGLES,arrays)
		var st=SurfaceTool.new()
		st.create_from(raw,0)
		st.index()
		st.generate_tangents()
		var mesh=st.commit()
		var path="res://Maps/District/"+file.get_basename()+".res"
		if ResourceSaver.save(mesh,path,ResourceSaver.FLAG_COMPRESS)!=OK:
			quit(1)
			return
	print("PASS district meshes")
	quit()
