extends RefCounted
const Kit=preload("res://Assets/kit.gd")
const AREA=Rect2(307,151,477,459)
var viewport:SubViewport
var pivot:Node3D
var camera:Camera3D
var model=""
var dragging=false
var angle=Vector2.ZERO
var span=Vector3.ONE

func select(ui,key):
	if key==model:return
	model=key
	dragging=false
	if !viewport:
		viewport=SubViewport.new()
		viewport.own_world_3d=true
		viewport.transparent_bg=true
		viewport.msaa_3d=Viewport.MSAA_2X
		viewport.size=Vector2i(720,720)
		ui.add_child(viewport)
		camera=Camera3D.new()
		camera.projection=Camera3D.PROJECTION_ORTHOGONAL
		viewport.add_child(camera)
		camera.position.z=5.
		pivot=Node3D.new()
		viewport.add_child(pivot)
	for node in pivot.get_children():node.free()
	pivot.basis=Basis.IDENTITY
	var obj=Kit.model(key,pivot)
	if key=="front/sentry_head":Kit.model("front/sentry_base",obj)
	var bounds=AABB()
	for mesh in obj.find_children("*","MeshInstance3D",true,false):
		var box=mesh.global_transform*mesh.get_aabb()
		bounds=box if !bounds.has_volume() else bounds.merge(box)
	obj.position-=bounds.get_center()
	span=bounds.size
	# Barrels face -Z. The igloo doorway and grenade details face +Z.
	var yaw=-2.04
	if key=="front/igloo":yaw=.8
	elif key.begins_with("orb"):yaw=.46
	angle=Vector2(yaw,-.105)
	rotate()

func rotate():
	pivot.basis=Basis(Vector3.RIGHT,angle.y)*Basis(Vector3.UP,angle.x)
	# Fit the diagonal sweep without changing the zoom as the object spins.
	camera.size=maxf(.01,span.length()*1.04 if span.z>span.x*1.3 else span[span.max_axis_index()]*1.62)
	viewport.render_target_update_mode=SubViewport.UPDATE_ONCE

func input(event):
	if event is InputEventMouseButton and event.button_index==MOUSE_BUTTON_LEFT:
		var was=dragging
		dragging=event.pressed and AREA.has_point(event.position)
		return was or dragging
	if event is InputEventMouseMotion and dragging:
		if !(event.button_mask&MOUSE_BUTTON_MASK_LEFT):
			dragging=false
			return false
		angle.x=wrapf(angle.x+event.relative.x*.012,-PI,PI)
		angle.y=clampf(angle.y+event.relative.y*.012,-1.48,1.48)
		rotate()
		return true
	return false

func draw(u):
	var center=AREA.get_center()
	for i in 12:
		u.draw_circle(center,225-i*15,Color("adadad08"),true,-1,true)
	u.draw_set_transform(center+Vector2(0,142),0,Vector2(1,.16))
	u.draw_circle(Vector2.ZERO,178,Color("10101080"),true,-1,true)
	u.draw_arc(Vector2.ZERO,178,.15,PI-.15,54,Color("69c7ff70"),6.,true)
	u.draw_set_transform(Vector2.ZERO)
	if viewport:
		u.draw_texture_rect(viewport.get_texture(),Rect2(center-Vector2.ONE*235,Vector2.ONE*470),false)
	var col=Color("68dbff") if dragging else Color("8ba7c7")
	for side in [-1,1]:
		var tip=center+Vector2(side*30,194)
		u.line(tip,tip+Vector2(-side*8,-6),col,2.)
		u.line(tip,tip+Vector2(-side*8,6),col,2.)
		u.line(tip,tip+Vector2(-side*23,0),col,2.)
