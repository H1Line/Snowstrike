extends Node3D
const Kit=preload("res://Assets/kit.gd")
const C=preload("res://Inventory/catalog.gd")
var gloves
var left
var right
var item
var identity=""
var team=-1
var action=0.0
var arc=preload("res://Player/throw_pose.gd").new()
var change=0.0
var fill=0.0
var stride=0.0
var turn=Vector2.ZERO
var last_angles=Vector2.ZERO
var jump=0.0
var run=0.0

func update(p,dt,t,fired,bob,angles,aim):
	if team!=p.team:
		team=p.team
		if !gloves:
			gloves=Node3D.new()
			add_child(gloves)
			var parts=preload("res://Player/outfit.gd").assemble(gloves,team,true)
			for side in ["L","R"]:
				var wrist=Node3D.new()
				gloves.add_child(wrist)
				if side=="L":left=wrist
				else:right=wrist
				for key in ["Palm","Cuff","Arm"]:
					var part=parts[key+side]
					part.reparent(wrist,false)
					part.rotation.x=PI*.5
					part.position=Vector3.BACK*{"Palm":0.0,"Cuff":.195,"Arm":.426}[key]
		for part in gloves.find_children("*","MeshInstance3D",true,false):
			part.material_override=Kit.costume(team,true)
	var manual=p.slot==7
	var id=str(p.slot,"/",p.kind)
	if identity!=id:
		if item:item.queue_free()
		item=Kit.model("orb"+str(p.kind) if manual else C.items[p.slot].model,self,Vector3.ZERO,0,.81 if manual else (.60 if p.slot in [3,5,6] else .72),true)
		change=.23
		identity=id
		action=0
		last_angles=angles
	if fired:action=1.0
	action=move_toward(action,0,dt/(.465 if manual else minf(.28,C.items[p.slot].delay)))
	change=maxf(0,change-dt)
	fill=lerpf(fill,float(p.refill>0),1-exp(-dt*13))
	var dip=sin(change*PI/.46)*.24+fill*.144
	var speed=Vector2(p.velocity.x,p.velocity.z).length()
	var step=clampf(speed/9,0,1) if p.motion.grounded and p.motion.slide<=0 and bob else .0
	stride+=dt*clampf(speed*1.82,3,17)
	run=lerpf(run,step,1-exp(-dt*8))
	jump=lerpf(jump,clampf(p.velocity.y*.003,-.036,.026) if bob else 0.0,1-exp(-dt*10))
	var v=Vector2(angle_difference(angles.x,last_angles.x),last_angles.y-angles.y)
	last_angles=angles
	turn=turn.lerp((v/maxf(.001,dt)).limit_length(5)*.004 if bob else Vector2.ZERO,1-exp(-dt*15))
	var sway=Vector3(sin(stride*.5)*run*.022+turn.x,absf(sin(stride))*.017*run+sin(t*2.75)*.003-jump-dip+turn.y,0)
	if manual:
		arc.advance(dt,p.draw_amount(),fired)
		var wind=arc.lift
		var cast=arc.sweep()
		right.position=arc.position(Vector3(.39,-.305,-.691),Vector3(.526,.197,-.635),Vector3(.23,.141,-.766),Vector3(.115,-.301,-.744))+sway
		right.rotation=Vector3(.61+.58*wind+.047*cast,.37+.31*wind+.42*cast,.52-.29*wind+.35*cast)
		left.position=Vector3(-.405,-.336,-.674)+sway+Vector3(.16*fill,.115*fill+.033*run,.032*cast)+Vector3(.04,.043,-.104)*wind
		left.rotation=Vector3(.61,-.27,-.52)
		item.position=right.position+Vector3(-.043,.139,-.043)
		item.visible=action<.34 and p.refill<=0 and p.available()>0
		right.position+=Vector3(-.244,.065,.016)*fill
		left.position+=Vector3(.061,-.023,.041)*fill
		right.rotation.z+=.59*fill
		left.rotation.z-=.59*fill
	else:
		arc.advance(1.0,0,false)
		var kick=sin(action*PI)
		var wide=p.slot in [3,5,6]
		item.position=Vector3(.225,-.203 if !wide else -.225,-.483)+sway+Vector3(0,kick*.014,.041*kick)
		item.rotation=Vector3(.034+kick*.063-.21*fill,.167+fill*.27,-.054-.47*fill)
		# Align the top of each model just under the centre reticle.
		var rest_y=.190 if wide else (.109 if p.slot in [1,4] else .098)
		var depth=.56 if wide else .48
		item.position=item.position.lerp(Vector3(0,-rest_y,-depth+.018*kick),aim)
		item.rotation=item.rotation.lerp(Vector3(.026*kick,0,0),aim)
		var frame=item.transform
		right.position=frame*Vector3(.049,-.152,.105)
		right.rotation=Vector3(.71,.554,1.24+fill*.48)
		var side=.149 if wide else .093
		left.position=frame*Vector3(-side,-.11 if !wide else -.176,-[.132,.217,.167,.178,.285,.233,.18][p.slot])
		left.rotation=Vector3(.115,-.38,-.88)
		left.position+=Vector3(-.097,-.033,.136)*fill
