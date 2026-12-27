extends Node3D
const Outfit=preload("res://Player/outfit.gd")
const SHOULDER=Vector3(.385,-.38,-.045)
const CUFF=Vector3(0.,-.022,Outfit.CUFF_Z)
const Kit=preload("res://Assets/kit.gd")
const C=preload("res://Inventory/catalog.gd")
# Seat the ball in the padding, in Hand.R space.
const PALM_CENTER=Vector3(-.1425,-.022,-.097)
const GRIP_TWIST=-.84035
var sleeve:MeshInstance3D
var arm:Skeleton3D
var grasp:Skeleton3D
var gloves
var left
var right
var item
var eyepiece:ShaderMaterial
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
var obstruction=0.
var tucked=0.
# Fore-end position, in model space. Both character rigs use the same anchors.
const FORE_END=[.112,.206,.162,.183,.254,.212,.159,0.,.273,.115,.214]

# Shared timing for both rigs. Wind up high on the left, cut across
# the sight line, then relax the wrist on the return below it.
static func slash(action):
	var t=1.-action
	return Vector3(smoothstep(0.,.24,t),smoothstep(.24,.59,t),smoothstep(.59,1.,t))

func update(p,dt,t,fired,bob,angles,aim):
	if team!=p.team:
		team=p.team
		if !gloves:
			gloves=Node3D.new()
			add_child(gloves)
			for side in ["L","R"]:
				var wrist=Node3D.new()
				gloves.add_child(wrist)
				if side=="L":left=wrist
				else:right=wrist
				for part in ["Jacket","Mittens"]:
					var limb=MeshInstance3D.new()
					limb.name=part
					limb.mesh=Outfit.winter_arm(side,part)
					limb.cast_shadow=GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
					wrist.add_child(limb)
					if part=="Jacket" and side=="R":
						sleeve=limb
						arm=Outfit.bind_sleeve(limb)
					if part=="Mittens":
						var fingers=Outfit.bind_hand(limb,side)
						if side=="R":grasp=fingers
		for limb in gloves.find_children("*","MeshInstance3D",true,false):
			limb.material_override=Kit.winter(str(limb.name),team,true)
	var manual=C.throwable(p.slot)
	var id=str(p.slot,"/",p.kind if p.slot==7 else 0)
	if identity!=id:
		if item:item.queue_free()
		item=Kit.model("orb"+str(p.kind) if p.slot==7 else C.items[p.slot].model,self,Vector3.ZERO,0,.81 if manual else (.60 if p.slot in [3,5,6,C.ROCKET] else .72),true)
		if manual:
			var ball=item.find_children("*","MeshInstance3D",true,false)[0]
			ball.material_override=ball.material_override.duplicate()
			ball.material_override.set_shader_parameter("grip_basis",Basis(Vector3.UP,GRIP_TWIST))
			ball.material_override.set_shader_parameter("held_snow",true)
		eyepiece=null
		if p.slot==C.SNIPER:
			var rifle=item.find_children("*","MeshInstance3D",true,false)[0]
			eyepiece=rifle.material_override.duplicate()
			rifle.material_override=eyepiece
		change=.23
		identity=id
		action=0
		last_angles=angles
	if eyepiece:eyepiece.set_shader_parameter("eye_relief",smoothstep(.55,.93,aim))
	gloves.visible=!eyepiece or aim<.89
	if fired:action=1.0
	action=move_toward(action,0,dt/(.465 if manual else (C.items[p.slot].delay if p.slot==C.ICICLE else minf(.28,C.items[p.slot].delay))))
	change=maxf(0,change-dt)
	fill=lerpf(fill,float(p.refill>0),1-exp(-dt*13))
	var dip=sin(change*PI/.46)*.21+fill*.065
	tucked=lerpf(tucked,obstruction,1.-exp(-dt*13.))
	var speed=Vector2(p.velocity.x,p.velocity.z).length()
	var step=clampf(speed/9,0,1) if p.motion.grounded and p.motion.slide<=0 and bob else .0
	stride+=dt*clampf(speed*1.82,3,17)
	run=lerpf(run,step,1-exp(-dt*8))
	jump=lerpf(jump,clampf(p.velocity.y*.003,-.036,.026) if bob else 0.0,1-exp(-dt*10))
	var v=Vector2(angle_difference(angles.x,last_angles.x),last_angles.y-angles.y)
	last_angles=angles
	turn=turn.lerp((v/maxf(.001,dt)).limit_length(5)*.004 if bob else Vector2.ZERO,1-exp(-dt*15))
	var sway=Vector3(sin(stride*.5)*run*.022+turn.x,absf(sin(stride))*.017*run+sin(t*2.75)*.003-jump-dip+turn.y,0)
	sleeve.transform=Transform3D.IDENTITY
	if p.slot==C.ICICLE:
		var phase=slash(action)
		var swing=phase.x*(1.-phase.z)
		var high=Vector3(-.035,.035,-.66)
		var cut=high.bezier_interpolate(Vector3(.065,-.03,-.83),Vector3(.44,-.21,-.85),Vector3(.66,-.32,-.61),phase.y)
		var wrist=Vector3(.548,-.297,-.691).lerp(cut,swing)
		var rest=Vector3(-1.,.145,-.225).normalized()
		var edge=Vector3(-.82,.55,.09).normalized().slerp(Vector3(-.54,-.74,-.39).normalized(),phase.y)
		var blade=rest.slerp(edge,swing).normalized()
		# The handle crosses the palm from the little finger to the thumb.
		# Keep the knuckles facing forward independently of the blade angle.
		var back=Vector3(0,-.71,1).slide(blade).normalized()
		var grip=Basis(blade.cross(back),blade,back).rotated(Vector3.FORWARD,deg_to_rad(5.)*(1.-swing))
		pose_throw(wrist,0.,swing,sway,grip)
		left.position=Vector3(-.419,-.343,-.815)+sway+Vector3(-.091,-.04,.097)*swing
		left.rotation=Vector3(.43,-.55,-.39-PI*.5)
		close_fist()
		var palm=(right.transform*grasp.get_bone_global_pose(1)).orthonormalized()
		item.position=palm*Vector3(-.056,.109,-.115)
		item.basis=grip.scaled_local(Vector3(.90,1.08,.90))
	elif manual:
		arc.advance(dt,p.draw_amount(),fired)
		var wind=arc.lift
		var cast=arc.sweep()
		# The ball sits between the curled tips and opposing thumb in hand space.
		var squeeze=smoothstep(.55,.79,arc.time)
		close_grip(squeeze,wind)
		var wrist=arc.position(Vector3(.452,-.395,-.724),Vector3(.568,.01,-.54),Vector3(.504,-.057,-.713),Vector3(.186,-.38,-.72))
		pose_throw(wrist,wind,cast,sway)
		left.position=Vector3(-.455,-.398,-.732)+sway+Vector3(.04,.043+.033*run,-.104)*wind
		left.rotation=Vector3(.52,-.30,-.56)
		var palm=(right.transform*grasp.get_bone_global_pose(1)).orthonormalized()
		item.position=palm*PALM_CENTER
		item.basis=palm.basis*Basis(Vector3.UP,GRIP_TWIST).scaled(Vector3.ONE*.81)
		if p.slot==7 and p.kind in C.GRENADES:
			# Keep the fuse and safety lever above the fingers throughout the wind-up.
			item.basis=Basis.from_euler(Vector3(-.16-.46*wind,.32+wind*.3,-.13)).scaled(Vector3.ONE*.81)
		item.visible=arc.time>.82 and p.refill<=0 and p.available()>0
	else:
		close_grip(.46)
		arc.advance(1.0,0,false)
		var kick=sin(PI*pow(1.-action,.55))
		var wide=p.slot in [3,5,6,C.ROCKET]
		var compact=p.slot in [0,C.GUIDED]
		var tuck=tucked*(1.-aim)
		var reload_progress=clampf(1.-p.refill/(.72+C.items[p.slot].capacity*.019),0.,1.)
		var insert=sin(PI*reload_progress)*fill
		# Keep the sights clear of the reticle at the hip. The support hand
		# follows the barrel and moves under the receiver during a reload.
		item.position=Vector3(.255,-.255 if wide else -.236,-.561 if compact else -.598)+sway
		item.position+=Vector3(-.041*fill,.012*kick-.069*tuck,.046*kick+.116*tuck)
		item.rotation=Vector3(.018+kick*(.104 if compact else .068)-.53*tuck+.1*fill,.164+fill*.31,-.076-.44*fill-.16*tuck+.028*kick)
		# Centre each Blender sight aperture on the projectile axis.
		var rest_y=.237*.60 if wide else (.201 if p.slot in [1,4] else (.226 if p.slot==C.SNIPER else .186))*.72
		var depth=.324 if eyepiece else (.56 if wide else .48)
		item.position=item.position.lerp(Vector3(0,-rest_y,-depth+(0. if eyepiece else .018*kick)),aim)
		item.rotation=item.rotation.lerp(Vector3.ZERO,aim)
		var frame=item.transform
		right.position=frame*Vector3(.049,-.152,.105)
		right.basis=frame.basis.orthonormalized()*Basis.from_euler(Vector3(.71,.43,1.22))
		var side=.149 if wide else .093
		var support=Vector3(-side,-.11 if !wide else -.176,-FORE_END[p.slot])
		left.position=frame*support.lerp(Vector3(-.064,-.22,.024),insert)+Vector3(-.044,-.066,.022)*sin(PI*insert)
		left.basis=frame.basis.orthonormalized()*Basis.from_euler(Vector3(.115+.54*insert,-.38,-.88+insert*.52))
		arm.set_bone_pose_rotation(1,Quaternion.IDENTITY)
	var climb=p.motion.ledge.pose()
	if climb.x>0.:
		var reach=climb.x*(1.-aim)
		left.position=left.position.lerp(Vector3(-.31,-.08-.32*climb.y,-.76+.18*climb.y),reach)
		left.rotation=left.rotation.lerp(Vector3(.30+.43*climb.y,-.21,-.86),reach)

# Two rigid links from shoulder to cuff. The pole holds the right elbow
# outside the shoulder-wrist line during both the throw and recovery.
func pose_throw(wrist,wind,cast,sway,grip=null):
	var reach=wrist-SHOULDER
	var axis=reach.normalized()
	var pole=Vector3(.64,-1.,.15).lerp(Vector3(1.,-1.10,-.95),wind)
	var outward=pole.slide(axis).normalized()
	var along=(reach.length_squared()+Outfit.UPPER_ARM**2-Outfit.FOREARM**2)/(2.*reach.length())
	var elbow=SHOULDER+axis*along+outward*sqrt(maxf(0.,Outfit.UPPER_ARM**2-along**2))
	var back=(elbow-wrist).normalized()
	var hand=overhand(wind,cast) if grip==null else grip
	var bend=Quaternion(hand.z,back)
	var limit=deg_to_rad(20.)
	if grip==null and bend.get_angle()>limit:
		hand=Basis(bend.slerp(Quaternion.IDENTITY,limit/bend.get_angle()))*hand
	right.basis=hand
	right.position=wrist+sway-hand*CUFF
	sleeve.basis=hand.inverse()*Basis(Quaternion(hand.z,back))*hand
	sleeve.position=CUFF-sleeve.basis*CUFF
	var upper=(hand*sleeve.basis).inverse()*(SHOULDER-elbow).normalized()
	arm.set_bone_pose_rotation(1,Quaternion(Vector3.BACK,upper))

# A narrow handle needs a tighter curl and shorter fingers than a snowball.
func close_fist():
	grasp.set_bone_pose_rotation(1,Quaternion.IDENTITY)
	grasp.set_bone_pose_rotation(2,Quaternion(Vector3.UP,.66))
	grasp.set_bone_pose_rotation(3,Quaternion(Vector3.UP,1.56))
	grasp.set_bone_pose_rotation(4,Quaternion(Vector3.RIGHT,-.42)*Quaternion(Vector3.BACK,1.16))
	grasp.set_bone_pose_rotation(5,Quaternion(Vector3.BACK,.68))
	grasp.set_bone_pose_scale(1,Vector3(1.09,1.05,1.16))
	grasp.set_bone_pose_scale(2,Vector3(.92,1.,1.16))
	grasp.set_bone_pose_scale(3,Vector3(.88,1.,1.3))
	grasp.set_bone_pose_scale(4,Vector3(1.,1.12,1.))

func close_grip(amount,wind=0.):
	apply_grip(grasp,amount,wind)

static func apply_grip(grasp,amount,wind):
	grasp.set_bone_pose_rotation(1,Quaternion(Vector3.UP,.068*amount*(1.-smoothstep(.0,.76,wind))))
	# Distribute the curl over both finger joints, keeping the thumb
	# opposed to the fingertips. All pads are seated before the ball appears.
	grasp.set_bone_pose_rotation(2,Quaternion(Vector3.UP,.22*amount))
	grasp.set_bone_pose_rotation(3,Quaternion(Vector3.UP,1.32*amount))
	grasp.set_bone_pose_rotation(4,Quaternion(Vector3.RIGHT,-.365*amount)*Quaternion(Vector3.BACK,1.18*amount)*Quaternion(Vector3.RIGHT,-.04*amount))
	grasp.set_bone_pose_rotation(5,Quaternion(Vector3.BACK,.58*amount))
	grasp.set_bone_pose_scale(1,Vector3(1.-.12*amount,1.,1.))
	grasp.set_bone_pose_scale(2,Vector3(1.-.16*amount,1.,1.+.82*amount))
	grasp.set_bone_pose_scale(3,Vector3(1.-.40*amount,1.,1.+1.25*amount))
	grasp.set_bone_pose_scale(4,Vector3(1.,1.+.61*amount,1.))

# The Winter mitten faces local -X. Its fingertips point along local -Z.
# Construct the overarm pose in camera space, independent of world pitch.
static func palm_frame(normal,fingers):
	var x=-normal.normalized()
	var y=fingers.cross(normal).normalized()
	return Basis(x,y,x.cross(y))

static func overhand(wind,cast):
	var ready=Basis.from_euler(Vector3(.415,.33,-1.085))
	# Turn 45 degrees toward the target in yaw. Fingers continue up
	# along the forearm, with the ball above and ahead of the wrist.
	var raised=palm_frame(Vector3(-1.,.19,-1.),Vector3(.07,1.,.12))
	var follow=palm_frame(Vector3(-.16,-.95,-.37),Vector3(-.39,.08,-1.))
	return ready.slerp(raised,smoothstep(0.,.76,wind)).slerp(follow,cast).orthonormalized()
