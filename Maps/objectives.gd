extends Node3D
const Kit=preload("res://Assets/kit.gd")
var dolls=[]
var zones=[]
var prev=-1
var previous_radius=0.
var marked_section

func territory(zone):
	# One instanced draw per territory. Keep the centre clear of capture markers.
	var shape=zone.edit_box()
	var size=shape.shape.size
	var pieces=[]
	for axis in [Vector3.RIGHT,Vector3.BACK]:
		var along=size.dot(axis)
		var across=Vector3(axis.z,0,axis.x)
		var count=ceili(along/2.)
		for side in [-1,1]:
			for i in count:
				var offset=across*side*size.dot(across)*.5+axis*along*((i+.5)/count-.5)
				var scale=axis*(along/count*.7)+across*.13+Vector3.UP*.025
				pieces.append(Transform3D(Basis.from_scale(scale),offset))
	var border=MultiMeshInstance3D.new()
	border.multimesh=MultiMesh.new()
	border.multimesh.transform_format=MultiMesh.TRANSFORM_3D
	border.multimesh.mesh=BoxMesh.new()
	border.multimesh.instance_count=pieces.size()
	for i in pieces.size():border.multimesh.set_instance_transform(i,pieces[i])
	var material=StandardMaterial3D.new()
	material.shading_mode=BaseMaterial3D.SHADING_MODE_UNSHADED
	material.albedo_color=Color("82daff")
	border.material_override=material
	border.cast_shadow=GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	add_child(border)
	border.global_transform=shape.global_transform
	border.global_position.y=zone.global_position.y+.065
	return border

func update(g):
	var r=g.rules
	visible=g.phase=="play"
	if !visible:return
	var radius=3.6
	var section=r.assault.current() if r.mode==3 and g.arena.level.has_meta("district") else null
	if prev!=r.mode or previous_radius!=radius or section!=marked_section:
		marked_section=section
		prev=r.mode
		previous_radius=radius
		for c in get_children():c.queue_free()
		dolls.clear()
		if r.mode==1:
			for i in 2:
				var doll=Kit.model("snowman",self,Vector3.ZERO,PI/2 if i else -PI/2)
				var flag=Kit.block(doll,Vector3(.88,.16,.88),6 if i==0 else 9)
				flag.position.y=1.28
				dolls.append(doll)
		zones.clear()
		if section:
			for zone in section.zones:
				zones.append(territory(zone) if zone.edit_box() else null)
		for n in (1 if r.mode==4 else 0):
			var zone=Node3D.new()
			zones.append(zone)
			add_child(zone)
			var segments=roundi(radius*7.8)
			for i in segments:
				var a=i*TAU/segments
				var m=Kit.block(zone,Vector3(.61,.10,.21),11)
				m.position=Vector3(sin(a)*radius,.05,cos(a)*radius)
				m.rotation.y=a
	if section:
		for i in zones.size():
			if !zones[i]:continue
			zones[i].visible=r.assault.eligible(section.zones[i])
			var captured=r.assault.controlled[i]
			var orange=captured!=(r.assault.phase==r.assault.Phase.COUNTER)
			var color=Color("ff8563") if orange else Color("82daff")
			if zones[i].material_override.albedo_color!=color:zones[i].material_override.albedo_color=color
	if r.mode==1:
		for i in 2:
			var p=g.players.get(r.flags[i])
			dolls[i].position=r.bases[i] if !p else p.position+p.smooth+Vector3.UP*2.08
			dolls[i].scale=Vector3.ONE*(.45 if p else 1.0)
			dolls[i].visible=!p or p.uid!=g.net.local
	if r.mode==4:zones[0].position=r.point()
