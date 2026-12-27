extends MeshInstance3D

func _init(team):
	var cloth=[Color("fd6a41"),Color("37bafa")][team]
	var panels=SurfaceTool.new()
	panels.begin(Mesh.PRIMITIVE_TRIANGLES)
	for side in [-1,1]:
		var apex=Vector3(0,3.04,-1.38)
		for j in 6:
			panels.set_color([Color("102345"),cloth,Color.WHITE,cloth,cloth,Color("162b47")][j])
			panels.add_vertex(apex)
			for k in [j,j+1]:
				panels.add_vertex(Vector3(side*k*.51,2.52+.22*sin(k*.82),.54+k*.105))
		for point in [Vector3(side*2.35,2.43,1.),apex]:
			var line=Vector3(side*.31,1.31,-.1)
			panels.set_color(Color("263552"))
			panels.add_vertex(point)
			panels.add_vertex(line+Vector3.RIGHT*.026)
			panels.add_vertex(line-Vector3.RIGHT*.026)
	var material=StandardMaterial3D.new()
	material.vertex_color_use_as_albedo=true
	material.shading_mode=BaseMaterial3D.SHADING_MODE_UNSHADED
	material.cull_mode=BaseMaterial3D.CULL_DISABLED
	mesh=panels.commit()
	material_override=material
