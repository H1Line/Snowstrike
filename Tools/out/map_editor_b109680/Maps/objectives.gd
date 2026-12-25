extends Node3D
const Kit=preload("res://Assets/kit.gd")
var dolls=[]
var zones=[]
var prev=-1
var previous_radius=0.

func update(g):
	var r=g.rules
	visible=g.phase=="play"
	if !visible:return
	var radius=3.6
	if prev!=r.mode or previous_radius!=radius:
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
	if r.mode==1:
		for i in 2:
			var p=g.players.get(r.flags[i])
			dolls[i].position=r.bases[i] if !p else p.position+p.smooth+Vector3.UP*2.08
			dolls[i].scale=Vector3.ONE*(.45 if p else 1.0)
			dolls[i].visible=!p or p.uid!=g.net.local
	if r.mode==4:zones[0].position=r.point()
