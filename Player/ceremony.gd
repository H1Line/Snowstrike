extends Node3D
const Pose=preload("res://Player/pose.gd")
const TEAM=["КОРАЛЛ","ЛАЗУРЬ"]
const TASKS=["Первыми наберите 25 устранений","Трижды принесите снеговика соперников на базу","Заморозьте соперников и спасайте своих","Захватывайте сектора по очереди","Удержите центр или устраните соперников. Выиграйте три раунда","Устраните соперников и избегайте метели"]
var g
var stage
var winners=[]
var time=0.
var flying=false
var fly=0.
var elapsed=0.
var duration=0.
var shown_serial=-1

func setup(game):
	g=game
	g.changed.connect(changed)
	changed()

func changed():
	if stage:
		stage.queue_free()
		stage=null
		winners.clear()
	flying=false
	if g.phase=="menu":shown_serial=-1
	if g.phase=="play" and g.serial!=shown_serial:
		shown_serial=g.serial
		duration=minf(4.5,g.rules.prep)
		elapsed=duration-g.rules.prep
		fly=0.
		flying=duration>1. and g.rules.round_no==1 and !g.practice
	if g.phase!="end" or g.rules.winner not in [0,1]:return
	var team=g.rules.winner
	for p in g.players.values():
		if p.team==team:winners.append([p.nick,p.kills,p.deaths,p.slot,p.kind])
	if winners.is_empty():return
	winners.sort_custom(func(a,b):return a[1]>b[1] if a[1]!=b[1] else a[2]<b[2])
	if winners.size()>5:winners.resize(5)
	time=0.
	stage=Node3D.new()
	add_child(stage)
	stage.position=Vector3(0,180,0)
	var accent=Color("f46d50") if team==0 else Color("42bffe")
	for i in winners.size():
		var side=lane(i)
		var actor=Pose.new()
		stage.add_child(actor)
		actor.setup(team)
		actor.position=Vector3(side*(1.12+.11*absf(side)),0,-absf(side)*.63)
		actor.rotation.y=PI+side*.12
		actor.pose(.05+i*.22,i,7,0)
	disc(Vector3(0,-.17,-.9),9.,9.,.31,Color("d4e8fc"))
	for i in winners.size():
		var pos=stage.get_child(i).position
		disc(pos+Vector3.DOWN*.019,.65,.68,.045,accent)
		disc(pos+Vector3.UP*.004,.59,.6,.015,Color("e4f6ff"))
	for side in [-1,1]:
		for i in 9:
			var spot=Vector3(side*(1.8+i*1.04),0,-8+(i%3)*1.5)
			var h=2.+(i*7%5)*.57
			for j in 3:
				disc(spot+Vector3.UP*(.33+j*.23)*h,.05,h*(.35-j*.055),h*.55,Color("335370"))
				disc(spot+Vector3.UP*(.41+j*.23)*h,.025,h*(.34-j*.055),h*.49,Color("bfd8ef"))
	var light=OmniLight3D.new()
	light.position=Vector3(0,3.8,2.4)
	light.omni_range=10
	light.light_energy=2.
	stage.add_child(light)

func lane(i):
	return [0,-1,1,-2,2][i] if winners.size()%2 else [-.5,.5,-1.5,1.5][i]

func disc(pos,top,bottom,h,col):
	var node=MeshInstance3D.new()
	var mesh=CylinderMesh.new()
	mesh.radial_segments=12
	mesh.top_radius=top
	mesh.bottom_radius=bottom
	mesh.height=h
	node.mesh=mesh
	var mat=StandardMaterial3D.new()
	mat.albedo_color=col
	node.material_override=mat
	stage.add_child(node)
	node.position=pos

func update(dt,camera):
	if flying:
		flying=g.rules.prep>.28 and g.rules.round_no==1
		if flying:
			# Integrate every rendered frame. Correct clock drift gradually between snapshots.
			var drift=duration-g.rules.prep-elapsed
			elapsed+=dt*clampf(1.+drift*3.,.75,1.3)
			fly=clampf(elapsed/(duration-.28),0.,1.)
			var t=smoothstep(0.,1.,fly)
			var center=Vector3.ZERO
			if g.rules.mode==3:
				var zones=g.rules.assault.sectors[0]
				for zone in zones:center+=zone
				center/=zones.size()
			var sign_x=-1. if g.players[g.net.local].team==0 else 1.
			camera.position=center+Vector3(sign_x*lerpf(29.,14.,t),lerpf(23.,12.,t),lerpf(15.,-9.,t))
			camera.look_at(center+Vector3.UP*1.4)
			camera.fov=64.
			g.view.hand.visible=false
	if !stage:return
	time+=dt
	var t=1.-pow(1.-minf(1.,time/1.35),3)
	camera.fov=43.
	camera.position=stage.position+Vector3(lerpf(.65,0.,t),lerpf(.28,.62,t),lerpf(7.7,4.7,t))
	camera.look_at(stage.position+Vector3(0,.96,0))
	g.view.hand.visible=false
	for i in winners.size():
		stage.get_child(i).pose(dt,time+i*.7,winners[i][3],winners[i][4],Vector3.ZERO,false,false,false,0.,false,false,true)

func intro(u):
	var team=g.players[g.net.local].team
	var objective="Не дайте соперникам захватить сектора" if team==1 and g.rules.mode==3 else TASKS[g.rules.mode]
	var a=smoothstep(0.,.14,fly)*(1.-smoothstep(.76,1.,fly))
	u.panel(0,0,1152,648,Color(.02,.07,.15,.23*a))
	var y=319+roundi((1.-a)*13)
	u.plate(216,y-68,720,127,Color(.034,.083,.16,.87*a),17)
	u.mid(TEAM[team],576,y,51,Color(u.teams[team],a),u.heavy)
	u.txt(objective,216,y+38,19,Color(u.snow,a),u.font,HORIZONTAL_ALIGNMENT_CENTER,720)
	u.panel(416,y+57,320*fly,3,Color(u.teams[team],a))
	u.panel(0,0,1152,648,Color(.03,.07,.14,smoothstep(.88,1.,fly)))

func results(u):
	var team=g.rules.winner
	var accent=u.teams[team]
	var won=team==g.players[g.net.local].team
	var t=smoothstep(.12,.78,time)
	u.panel(0,0,1152,130,Color("0b192cda"))
	u.mid("ПОБЕДА" if won else "ПОРАЖЕНИЕ",576,79-20*(1-t),56,u.snow,u.heavy)
	u.mid(TEAM[team],576,114,20,accent,u.heavy)
	for i in winners.size():
		var p=winners[i]
		var at=g.view.camera.unproject_position(stage.get_child(i).global_position)
		var y=clampf(at.y+7,437,485)+30*(1.-t)
		var x=clampf(at.x,95,1057)
		u.card(x-89,y,178,55,accent,Color("0b192cef"))
		var size=16
		while size>10 and u.heavy.get_string_size(p[0],HORIZONTAL_ALIGNMENT_LEFT,-1,size).x>164:size-=1
		u.txt(p[0],x-83,y+22,size,u.snow,u.heavy,HORIZONTAL_ALIGNMENT_CENTER,166)
		u.txt("Устр",x-76,y+43,13,u.soft)
		u.right(p[1],x-9,y+43,14,accent,u.heavy)
		u.txt("Выб",x+10,y+43,13,u.soft)
		u.right(p[2],x+74,y+43,14,u.snow,u.heavy)
	u.panel(0,557,1152,91,Color("0b192cef"))
	var key=g.prefs.key(11)
	var width=u.heavy.get_string_size(key,HORIZONTAL_ALIGNMENT_LEFT,-1,14).x+22
	u.badge(key,36,590,width,28,u.soft)
	u.txt("Таблица",48+width,610,16,u.snow,u.heavy)
	u.rewards(583)
	u.button("leave","В главное меню",445,593,262,39)
	u.right("Осталось %d с"%ceili(g.remaining),1110,611,16,u.soft)
	u.panel(0,0,1152,648,Color(.03,.07,.14,1.-smoothstep(.04,.55,time)))
