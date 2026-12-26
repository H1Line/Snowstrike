extends RefCounted
const shader=preload("res://Assets/frost.gdshader")
const atlas=preload("res://Assets/polar.png")
static var cache={}
static var mats={}
static func material(tile=-1,closeup=false,tint=Color.WHITE):
	var key=str(tile,closeup,tint)
	if !mats.has(key):
		var m=ShaderMaterial.new()
		m.shader=shader
		m.set_shader_parameter("gouache",preload("res://Assets/paint/Gouache.png"))
		m.set_shader_parameter("atlas",atlas)
		m.set_shader_parameter("surface_color",preload("res://Assets/paint/SurfaceColor.png"))
		m.set_shader_parameter("surface_normal",preload("res://Assets/paint/SurfaceNormal.png"))
		m.set_shader_parameter("surface_orm",preload("res://Assets/paint/SurfaceORM.png"))
		m.set_shader_parameter("tile",tile)
		m.set_shader_parameter("painted",tile<=-2)
		m.set_shader_parameter("close_up",closeup)
		m.set_shader_parameter("tint",tint)
		mats[key]=m
	return mats[key]

static func winter(part,team,closeup=false):
	var id=str(part,team,closeup)
	if !mats.has(id):
		var m=ShaderMaterial.new()
		m.shader=preload("res://Assets/wardrobe.gdshader")
		m.set_shader_parameter("wash",load("res://Assets/paint/"+part+".png"))
		m.set_shader_parameter("blue",team==1 and part in ["Jacket","Hat","Mittens"])
		m.set_shader_parameter("close_up",closeup)
		mats[id]=m
	return mats[id]

# One immutable material per drawing. Swapping one actor cannot change another's expression.
static func face(frame):
	var id=str("face/",frame)
	if !mats.has(id):
		var face_mat=winter("PlayerHead",0).duplicate()
		face_mat.set_shader_parameter("expressions",preload("res://Assets/paint/Expressions.png"))
		face_mat.set_shader_parameter("expression",frame)
		mats[id]=face_mat
	return mats[id]

static func costume(team,closeup=false):
	var id=str("coat",team,closeup)
	if !mats.has(id):
		var cloth=ShaderMaterial.new()
		cloth.shader=preload("res://Assets/cloth.gdshader")
		cloth.set_shader_parameter("gouache",preload("res://Assets/paint/Gouache.png"))
		cloth.set_shader_parameter("atlas",atlas)
		cloth.set_shader_parameter("team",team)
		cloth.set_shader_parameter("close_up",closeup)
		var ink=ShaderMaterial.new()
		ink.shader=preload("res://Assets/ink.gdshader")
		if !closeup:cloth.next_pass=ink
		mats[id]=cloth
	return mats[id]

static func model(id,parent,pos=Vector3.ZERO,angle=0.0,scale_factor=1.0,closeup=false):
	var details=preload("res://Assets/arsenal.gd")
	if id=="icicle":
		var blade=Node3D.new()
		parent.add_child(blade)
		blade.position=pos
		blade.rotation.y=angle
		blade.scale*=scale_factor
		details.add_details(blade,id,material(-2,closeup),closeup)
		return blade
	if id.begins_with("orb") and int(id.trim_prefix("orb"))>=5:
		var snow=model("orb0",parent,pos,angle,scale_factor,closeup)
		if id!="orb11":details.add_details(snow,id,material(-2,closeup),closeup)
		return snow
	var painted=id.begins_with("front/") or id.begins_with("orb") or id in ["drift","crate","bench","lamp","pine","birch0","cover","garage0","garage1","tower","snowman"]
	if !cache.has(id):
		var path={"pine":"fir","birch0":"tree","cover":"barrier","garage0":"garage","garage1":"garage"}.get(id,id)
		if painted and !id.contains("/"):path="front/"+path
		cache[id]=load("res://Assets/models/"+path+".glb")
	var node=cache[id].instantiate()
	node.position=pos
	node.rotation.y=angle
	node.scale*=scale_factor
	parent.add_child(node)
	for mesh in node.find_children("*","MeshInstance3D",true,false):
		mesh.material_override=material(-2 if painted else -3,closeup)
		if closeup:mesh.cast_shadow=GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	return node

static func play(node,clip,loop=false,speed=1.0):
	var anim=node.find_child("AnimationPlayer",true,false)
	if anim and anim.has_animation(clip):
		if loop and anim.current_animation==clip:return
		if loop:anim.get_animation(clip).loop_mode=Animation.LOOP_LINEAR
		anim.play(clip,0.07,speed)

static func block(parent,sz,tile):
	var mesh=MeshInstance3D.new()
	mesh.mesh=BoxMesh.new()
	mesh.mesh.size=sz
	mesh.material_override=material(tile)
	parent.add_child(mesh)
	return mesh