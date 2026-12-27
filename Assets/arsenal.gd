extends RefCounted

# One cached, vertex-painted mesh per attachment, shared by portraits and live actors.
const C=preload("res://Inventory/catalog.gd")
const STEEL="344863"
const RIM="92b5cd"
static var meshes={}
var surface=SurfaceTool.new()

func part(mesh,at,color,rotation=Vector3.ZERO,stretch=Vector3.ONE):
	var data=mesh.get_mesh_arrays()
	var basis=Basis.from_euler(rotation).scaled_local(stretch)
	var normal=basis.inverse().transposed()
	var paint=Color(color).srgb_to_linear()
	var indices=data[Mesh.ARRAY_INDEX]
	for i in (indices if indices!=null and indices.size()>0 else range(data[Mesh.ARRAY_VERTEX].size())):
		surface.set_color(paint)
		surface.set_normal((normal*data[Mesh.ARRAY_NORMAL][i]).normalized())
		surface.set_uv(data[Mesh.ARRAY_TEX_UV][i])
		surface.set_uv2(Vector2(.06,.5))
		surface.add_vertex(at+basis*data[Mesh.ARRAY_VERTEX][i])

func bar(at,size,color,rotation=Vector3.ZERO):
	var m=BoxMesh.new()
	m.size=size
	part(m,at,color,rotation)

func cone(y,bottom,top,h,color):
	var m=CylinderMesh.new()
	m.radial_segments=8
	m.rings=0
	m.top_radius=top
	m.bottom_radius=bottom
	m.height=h
	part(m,Vector3.UP*y,color)

func ring(at,r,width,color,rotation=Vector3.ZERO):
	var m=TorusMesh.new()
	m.inner_radius=r-width
	m.outer_radius=r+width
	m.rings=20
	m.ring_segments=6
	part(m,at,color,rotation)

func grenade(k):
	var accent=C.colors[k]
	cone(.102,.058,.044,.032,STEEL)
	cone(.119,.044,.044,.009,accent)
	cone(.134,.031,.031,.023,RIM)
	bar(Vector3(.015,.149,0),Vector3(.108,.013,.028),STEEL)
	bar(Vector3(.089,.093,0),Vector3(.016,.13,.028),STEEL,Vector3(0,0,.39))
	ring(Vector3(-.052,.128,.018),.027,.0045,"ffd476",Vector3(PI*.5,0,0))
	for row in (3 if k==C.FRAG else 2):
		var y=-.034+row*(.037 if k==C.FRAG else .062)
		for i in 8:
			var a=i*PI/4+row*.18
			var pos=Vector3(sin(a),0,cos(a))*.103+Vector3.UP*y
			var rot=Vector3(-y*8,a,0)
			bar(pos,Vector3(.043,.029,.019),STEEL,rot)
			bar(pos+Vector3(sin(a),0,cos(a))*.011,Vector3(.031,.014,.006),accent,rot)
	if k==C.SMOKE:ring(Vector3.UP*.062,.091,.009,"76eaff")

func ice_blade(closeup):
	# The view mitten needs a longer grip behind the fist.
	var wraps=15 if closeup else 6
	var extra=(wraps-6)*.028
	cone(-.006-extra*.5,.032,.039,.18+extra,STEEL)
	for i in wraps:cone(.059-i*.028,.037,.04,.012,"70cbdc")
	cone(-.106-extra,.013,.048,.036,"89d8ff")
	cone(.088,.064,.071,.036,"3887b3")
	cone(.126,.071,.051,.042,"d8f8ff")
	var length=.345 if closeup else .31
	cone(.145+length*.5,.051,.002,length,"8ee4ff")
	for i in 4:
		var rot=Vector3(-atan(.045/length),i*PI*.5,0)
		bar(Vector3(0,.145+length*.27,.036).rotated(Vector3.UP,i*PI*.5),Vector3(.009,length*.55,.009),"eaffff",rot)

func build(id,closeup=false):
	surface.begin(Mesh.PRIMITIVE_TRIANGLES)
	if id=="icicle":ice_blade(closeup)
	else:
		var k=int(id.trim_prefix("orb"))
		if k in C.GRENADES:grenade(k)
		elif k==C.BOUNCE:
			for rot in [Vector3.ZERO,Vector3(PI*.5,0,0),Vector3(0,0,PI*.5)]:
				ring(Vector3.ZERO,.106,.011,"36b491",rot)
		elif k==C.STONE:
			var rock=SphereMesh.new()
			rock.radial_segments=7
			rock.rings=4
			part(rock,Vector3(.034,.051,.045),"55516a",Vector3(.2,.3,.1),Vector3(.15,.128,.129))
			ring(Vector3.ZERO,.108,.006,C.colors[k],Vector3(-.22,0,-.28))
		elif k==C.TRANSFER:
			for side in [-1,1]:
				ring(Vector3.UP*side*.035,.105,.009,"13b9e8" if side==1 else "475adc")
				for i in 3:
					var a=i*TAU/3
					var pos=Vector3(sin(a)*.11,.032*side,cos(a)*.11)
					for s in [-1,1]:
						bar(pos+Vector3.UP*s*.012,Vector3(.041,.011,.014),"243973",Vector3(0,a,-side*s*.74))
	surface.index()
	surface.generate_tangents()
	return surface.commit()

static func add_details(root,id,material,closeup):
	var key="icicle_view" if id=="icicle" and closeup else id
	if !meshes.has(key):meshes[key]=new().build(id,closeup)
	var mesh=MeshInstance3D.new()
	mesh.mesh=meshes[key]
	mesh.material_override=material
	if closeup:mesh.cast_shadow=GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	root.add_child(mesh)
