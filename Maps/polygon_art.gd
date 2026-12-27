extends RefCounted

# A single painted mesh per mast or garland, including the small fittings.
var art=SurfaceTool.new()
const RED=Color("df573b")
const NAVY=Color("293558")
const SNOW=Color("dde9fc")
const GOLD=Color("ffbd51")

func _init():
	art.begin(Mesh.PRIMITIVE_TRIANGLES)

func triangle(a,b,c,color):
	art.set_color(color)
	for v in [a,b,c]:art.add_vertex(v)

func tube(a,b,r,color):
	var axis=(b-a).normalized()
	var normal=axis.cross(Vector3.RIGHT if absf(axis.x)<.9 else Vector3.UP).normalized()*r
	for j in 6:
		var u=normal.rotated(axis,j*TAU/6.)
		var v=normal.rotated(axis,(j+1)*TAU/6.)
		triangle(a+u,b+u,a+v,color)
		triangle(b+u,b+v,a+v,color)

func finish(parent,at):
	art.generate_normals()
	var node=MeshInstance3D.new()
	node.mesh=art.commit()
	var mat=StandardMaterial3D.new()
	mat.vertex_color_use_as_albedo=true
	mat.cull_mode=BaseMaterial3D.CULL_DISABLED
	mat.roughness=.91
	node.material_override=mat
	node.position=at
	node.visibility_range_end=280
	parent.add_child(node)
	return node

func garland(parent,at,span,color):
	var prev=Vector3.ZERO
	for j in range(1,21):
		var next=span*j/20.+Vector3.DOWN*sin(j*PI/20.)*1.05
		tube(prev,next,.027,NAVY)
		var flag=[color,SNOW,GOLD][j%3]
		triangle(prev.lerp(next,.18),prev.lerp(next,.82),prev.lerp(next,.5)+Vector3.DOWN*.64,flag)
		prev=next
	finish(parent,at)

func radar(parent,at,levels):
	for k in levels:
		var color=RED if k%2==0 else SNOW
		for j in 4:
			var a=Vector3(1.,2.*k,1.).rotated(Vector3.UP,j*PI/2.)
			var b=a.rotated(Vector3.UP,PI/2.)
			var up=Vector3.UP*2.
			tube(a,a+up,.12,color)
			tube(a,b,.09,NAVY)
			tube(a,b+up,.065,color)
			tube(b,a+up,.065,color)
	var pole=Vector3.UP*2.*levels
	tube(pole-Vector3.UP*2,pole+Vector3.UP*2,.24,NAVY)
	var center=pole+Vector3.UP*2.
	var normal=Vector3(.34,.67,.68).normalized()
	var tangent=Vector3.RIGHT.cross(normal).normalized()
	for j in 20:
		var a=center+normal*1.58+tangent.rotated(normal,j*TAU/20.)*3.35
		var b=center+normal*1.58+tangent.rotated(normal,(j+1)*TAU/20.)*3.35
		triangle(center,a,b,SNOW if j%2 else Color("98b5dc"))
		tube(a,b,.07,RED)
		tube(center,a,.044,NAVY)
		if j%5==0:tube(a,center+normal*3.65,.042,NAVY)
	tube(center+normal*3.39,center+normal*3.93,.36,GOLD)
	return finish(parent,at)
