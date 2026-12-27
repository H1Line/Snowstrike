extends Node3D
# Authoring units in the supplied Winter skeleton. Game characters face -Z.
const Kit=preload("res://Assets/kit.gd")
const C=preload("res://Inventory/catalog.gd")
const SCALE=.322
var meshes={}
var expression=preload("res://Player/expression.gd").new()
var item
var identity=""
var team=-1
var rig
var skeleton:Skeleton3D
var player:AnimationPlayer
var bones={}
var clip=""
var recoil=0.
var reload_weight=0.
const Hands=preload("res://Player/hands.gd")
var arc=preload("res://Player/throw_pose.gd").new()
var throw_tracks={}
var original={}
var casting:Animation
var last_air=false
var landing=0.
var lower=0.
var hips_rest=null

func setup(id):
	if team==id:return
	team=id
	if !rig:
		rig=preload("res://Assets/models/winter.glb").instantiate()
		add_child(rig)
		rig.rotation.y=PI
		rig.position.y=.003
		rig.scale=Vector3.ONE*SCALE
		skeleton=rig.get_node("Player_Rig/Skeleton3D")
		for i in skeleton.get_bone_count():bones[String(skeleton.get_bone_name(i))]=i
		player=rig.get_node("AnimationPlayer")
		player.callback_mode_process=AnimationMixer.ANIMATION_CALLBACK_MODE_PROCESS_MANUAL
		for anim in ["Idle","CrouchIdle","CrouchWalk","Walk","Run","StrafeLeft","StrafeRight","Zipline"]:
			player.get_animation(anim).loop_mode=Animation.LOOP_LINEAR
		casting=player.get_animation("ThrowSnowball")
		# Sample the upper body independently so a throw never freezes the legs.
		for i in casting.get_track_count():
			if casting.track_get_type(i)!=Animation.TYPE_ROTATION_3D:continue
			var key=String(casting.track_get_path(i).get_concatenated_subnames())
			if key.begins_with("Clavicle") or key.begins_with("UpperArm") or key.begins_with("Forearm") or key.begins_with("Hand") or key in ["Chest","Spine"]:
				throw_tracks[bones[key]]=i
		for m in rig.find_children("*","MeshInstance3D",true,false):meshes[String(m.name)]=m
	for key in meshes:
		meshes[key].material_override=Kit.face(expression.frame) if key=="PlayerHead" else Kit.winter(key,team)

func point(key):
	return skeleton.get_bone_global_pose(bones[key]).origin

func adjust(index,rotation):
	if !original.has(index):original[index]=skeleton.get_bone_pose_rotation(index)
	skeleton.set_bone_pose_rotation(index,rotation)

func aim_bone(key,goal):
	var i=bones[key]
	var frame=skeleton.get_bone_global_pose(i)
	var turn=Quaternion(frame.basis.y.normalized(),(goal-frame.origin).normalized())
	var parent=skeleton.get_bone_global_pose(skeleton.get_bone_parent(i))
	adjust(i,(parent.basis.inverse()*Basis(turn)*frame.basis).orthonormalized().get_rotation_quaternion())

func reach(side,goal):
	var shoulder=point("UpperArm."+side)
	var dir=(goal-shoulder).normalized()
	var out=Vector3(-1 if side=="R" else 1,-1.7,-.3).slide(dir).normalized()
	var distance=minf(1.11,goal.distance_to(shoulder))
	var along=(distance*distance+.42*.42-.71*.71)/maxf(.1,2*distance)
	var elbow=shoulder+dir*along+out*sqrt(maxf(.001,.42*.42-along*along))
	aim_bone("UpperArm."+side,elbow)
	aim_bone("Forearm."+side,goal)
	aim_bone("Hand."+side,goal)

func turn_hand(side,orientation,weight):
	var hand=bones["Hand."+side]
	var parent=skeleton.get_bone_global_pose(skeleton.get_bone_parent(hand))
	var local=(parent.basis.inverse()*orientation).orthonormalized().get_rotation_quaternion()
	adjust(hand,skeleton.get_bone_pose_rotation(hand).slerp(local,weight))

# Keep the boots planted while retargeting the high crouch to the existing hull.
func crouch_pose(amount):
	var ankles=[]
	for side in ["L","R"]:ankles.append(skeleton.get_bone_global_pose(bones["Foot."+side]))
	hips_rest=skeleton.get_bone_pose_position(bones.Hips)
	var hips=skeleton.get_bone_global_pose(bones.Hips)
	hips.origin+=Vector3(0,-.66,-.19)*amount
	skeleton.set_bone_global_pose(bones.Hips,hips)
	for side in ["L","R"]:
		var foot=ankles.pop_front()
		var start=point("Thigh."+side)
		var d=foot.origin-start
		var pole=Vector3(.34 if side=="L" else -.34,0,1).slide(d.normalized()).normalized()
		var along=(d.length_squared()+.677*.677-.73*.73)/maxf(.1,2*d.length())
		var knee=start+d.normalized()*along+pole*sqrt(maxf(.001,.677*.677-along*along))
		aim_bone("Thigh."+side,knee)
		aim_bone("Shin."+side,foot.origin)
		adjust(bones["Foot."+side],(skeleton.get_bone_global_pose(bones["Shin."+side]).basis.inverse()*foot.basis).orthonormalized().get_rotation_quaternion())
	for key in ["Spine","Neck"]:
		var i=bones[key]
		var parent=skeleton.get_bone_global_pose(skeleton.get_bone_parent(i)).basis
		var tilt=Basis(Vector3.RIGHT,(.46 if key=="Spine" else -.39)*amount)
		adjust(i,(parent.inverse()*tilt*skeleton.get_bone_global_pose(i).basis).orthonormalized().get_rotation_quaternion())

func locomotion(velocity,duck,sliding,air,ride,dash):
	if ride:return "Zipline"
	if sliding:return "Slide"
	if dash:return "AirDash"
	if air:return "Jump_InPlace" if velocity.y>0 else "Fall"
	if landing>0:return "Land"
	var speed=Vector2(velocity.x,velocity.z).length()
	if duck:return "CrouchWalk" if speed>.5 else "CrouchIdle"
	if speed<.5:return "Idle"
	if absf(velocity.x)>absf(velocity.z)*1.25:return "StrafeRight" if velocity.x>0 else "StrafeLeft"
	return "Run" if speed>5.3 else "Walk"

func pose(dt,t,slot,kind,velocity=Vector3.ZERO,duck=false,sliding=false,air=false,pitch=0.0,fired=false,filling=false,menu=false,draw=0.0,climb=Vector2.ZERO,ride=false,dash=false,hp=100):
	var old=expression.frame
	var drawing=expression.advance(dt,t,menu,hp,draw,fired and C.throwable(slot),!C.throwable(slot) or sliding or duck,dash or ride)
	if old!=drawing:meshes.PlayerHead.material_override=Kit.face(drawing)
	for index in original:skeleton.set_bone_pose_rotation(index,original[index])
	original.clear()
	if hips_rest!=null:
		skeleton.set_bone_pose_position(bones.Hips,hips_rest)
		hips_rest=null
	if last_air and !air and velocity.length()<2:landing=.21
	last_air=air
	landing=maxf(0,landing-dt)
	var next=locomotion(velocity,duck,sliding,air,ride,dash)
	if next!=clip:
		player.play(next,.105)
		clip=next
	player.advance(dt)
	if clip=="Slide" and player.current_animation_position>.46:player.seek(.46,true)
	lower=move_toward(lower,float(clip in ["CrouchWalk","CrouchIdle"]),dt*8.)
	if lower>0:crouch_pose(lower)
	var key=str(slot,"/",kind if slot==7 else 0)
	if identity!=key:
		if item:item.queue_free()
		identity=key
		reload_weight=0.
		recoil=0.
		item=Kit.model("orb"+str(kind) if slot==7 else C.items[slot].model,self)
		item.scale*=1.08 if C.throwable(slot) else .74
		arc.advance(1.,0.,false)
	item.visible=!ride and climb.x<.2
	if climb.x>0:
		for side in ["L","R"]:
			reach(side,point("UpperArm."+side)+Vector3(0,.63-climb.y,.86))
	if !item.visible:return
	if slot==C.ICICLE:
		recoil=1. if fired else maxf(0,recoil-dt/C.items[slot].delay)
		var phase=Hands.slash(recoil)
		var swing=phase.x*(1.-phase.z)
		var aim=Basis(Vector3.RIGHT,clampf(pitch,-.85,.85))
		aim_bone("Clavicle.R",point("Clavicle.R")+Vector3(-.53,-.04,.21+.23*swing))
		var shoulder=rig.transform*point("UpperArm.R")
		var cut=Vector3(-.21,.23,-.27).lerp(Vector3(.51,-.14,-.27),phase.y)
		cut.z-=.19*sin(PI*phase.y)
		var target=rig.transform*point("Chest")+aim*Vector3(.254,.018,-.308).lerp(cut,swing)
		item.position=shoulder+(target-shoulder).limit_length(1.11*SCALE)
		var blade=Vector3(-.71,.56,-.44).normalized().slerp(Vector3(.81,-.44,-.38).normalized(),phase.y)
		var rest=Basis.from_euler(Vector3(-.36,0,.22))
		item.basis=aim*Basis(Quaternion(rest.y,blade).slerp(Quaternion.IDENTITY,1.-swing))*rest
		reach("R",rig.transform.affine_inverse()*item.position)
	elif C.throwable(slot):
		arc.advance(dt,draw,fired)
		var weight=smoothstep(.0,.13,arc.lift) if arc.time>=1. else 1.-smoothstep(.72,1.,arc.time)
		if weight>0:
			var frame=lerpf(4.,15.,arc.lift) if arc.time>=1. else lerpf(16.,34.,arc.time)
			for i in throw_tracks:
				var target=casting.rotation_track_interpolate(throw_tracks[i],frame/30.)
				adjust(i,skeleton.get_bone_pose_rotation(i).slerp(target,weight))
		if menu:
			reach("R",Vector3(-1.32,2.77,1.03))
		elif weight<1.:
			# Lift the resting mitten clear of the jacket and blend into the throw.
			var chest=point("Chest")
			var ready=chest+Vector3(-.77,-.32+pitch*.23,.84)
			reach("R",ready.lerp(point("Fingers.R"),weight))
		# In the Winter rig local Y follows the fingers, -Z is the palm normal.
		# Cup the mitten under the object and let the throw animation take over.
		var ready_hand=Basis(Vector3.RIGHT,PI*.5+.09)
		turn_hand("R",ready_hand,1.-weight)
		var hand=skeleton.get_bone_global_pose(bones["Hand.R"])
		var centre=hand*Vector3(0,.27,-.427)
		item.position=rig.transform*centre
		if slot==7 and kind in C.GRENADES:item.rotation=Vector3(.16-.5*arc.lift,-.32,.1)
		item.visible=arc.time>.67 and !filling
	else:
		recoil=1. if fired else maxf(0,recoil-dt*6.)
		reload_weight=lerpf(reload_weight,float(filling),1.-exp(-dt*12.))
		var compact=slot in [0,2,C.GUIDED]
		var wide=slot in [3,5,6,C.ROCKET]
		# Roll the shoulders forward so both wrists stay clear of the coat.
		aim_bone("Clavicle.L",point("Clavicle.L")+Vector3(.48,-.04,.36))
		aim_bone("Clavicle.R",point("Clavicle.R")+Vector3(-.56,-.04,.18))
		var tilt=clampf(pitch-reload_weight*.24+recoil*.09,-.85,.85)
		var aim=Basis.from_euler(Vector3(tilt,.16,-.05-.42*reload_weight))
		var chest=rig.transform*point("Chest")
		item.basis=aim.scaled_local(Vector3.ONE*(.71 if compact else .60))
		# Pitch around the receiver. Swinging from the chest folds the trigger
		# hand into the jacket when looking down or loading a magazine.
		item.position=chest+Vector3(.046,.113+.102*sin(tilt)-.025*reload_weight,(-.346 if compact else -.38)+.018*recoil)
		item.position.z+=sin(tilt)*(.078 if tilt<0. else .051)
		var inv=rig.transform.affine_inverse()
		# The short arms of the Winter rig brace the near end of the fore-end.
		var grip=Vector3(-.112 if !wide else -.149,-.125 if !wide else -.158,-Hands.FORE_END[slot]*.44)
		grip=grip.lerp(Vector3(-.088,-.195,.021),reload_weight)
		var shoulder=rig.transform*point("UpperArm.L")
		var delta=item.transform*grip-shoulder
		item.position+=delta.limit_length(1.11*SCALE)-delta
		reach("R",inv*(item.transform*Vector3(.068,-.16,.135)))
		reach("L",inv*(item.transform*grip))
