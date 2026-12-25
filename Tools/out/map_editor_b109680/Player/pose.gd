extends Node3D
# Runtime pose of the split Blender model, in character-local coordinates.
const Kit=preload("res://Assets/kit.gd")
const C=preload("res://Inventory/catalog.gd")
var meshes={}
var item
var identity=""
var phase=0.0
var gait=0.0
var lower=0.0
var skid=0.0
var leap=0.0
var action=0.0
var arc=preload("res://Player/throw_pose.gd").new()
var changing=0.0
var heading=Vector3.FORWARD

var team=-1
func setup(id):
	if team==id:return
	team=id
	if meshes.is_empty():meshes=preload("res://Player/outfit.gd").assemble(self,team)
	for m in meshes.values():m.material_override=Kit.costume(team)

func limb(key,origin,target,length):
	var mesh=meshes[key]
	var v=target-origin
	mesh.position=origin
	mesh.basis=Basis(Quaternion(Vector3.DOWN,v.normalized())).scaled_local(Vector3(1,v.length()/length,1))

func bend(start,end,pole,length):
	var d=end-start
	var off=pole.slide(d.normalized()).normalized()
	return (start+end)*.5+off*sqrt(maxf(.0004,length*length-d.length_squared()*.25))

func pose(dt,t,slot,kind,velocity=Vector3.ZERO,duck=false,sliding=false,air=false,pitch=0.0,fired=false,filling=false,menu=false,draw=0.0):
	var key=str(slot,"/",kind)
	if identity!=key:
		if item:item.queue_free()
		identity=key
		item=Kit.model("orb"+str(kind) if slot==7 else C.items[slot].model,self)
		item.scale*=1.14 if slot==7 else .81
		changing=.29 if !menu else 0.
	if fired:action=1
	action=move_toward(action,0,dt*(2.45 if slot==7 else 5.7))
	changing=maxf(0,changing-dt)
	var blend=1-exp(-dt*15)
	arc.advance(dt,draw,fired and slot==7)
	var wind=arc.lift
	var cast=arc.sweep() if slot==7 else 0.0
	var horizontal=Vector3(velocity.x,0,velocity.z)
	var speed=horizontal.length()
	if speed>.3:heading=heading.lerp(horizontal.normalized(),blend)
	gait=lerpf(gait,minf(1,speed/5),blend)
	lower=lerpf(lower,float(duck),blend)
	skid=lerpf(skid,float(sliding),blend)
	leap=lerpf(leap,float(air),blend)
	phase+=dt*clampf(speed*2.35,4,19)
	var pulse=sin(t*3)*.011
	var walking=gait*(1-leap)*(1-skid)
	var hip=Vector3(0,.57-.227*lower-.068*skid+.022*absf(sin(phase))*walking,0)
	var lean=-.15*gait-.26*lower+.69*skid
	var torso=Basis(Vector3.RIGHT,lean)*Basis(Vector3.UP,sin(phase)*.127*walking+.17-.45*wind+.35*cast)
	var coat=meshes.Coat
	coat.position=hip+Vector3.UP*pulse
	coat.basis=torso
	var face=meshes.Face
	face.position=coat.position+torso*Vector3(0,.483,0)
	face.rotation=Vector3(pitch*.42+.035*sin(t*2.1),.04 if menu else .0,sin(t*1.6)*.045)
	for key_name in ["Hair","Hat"]:meshes[key_name].transform=face.transform
	meshes.Scarf.transform=coat.transform
	var base=coat.position+torso*Vector3(.0,.37,0)
	var prepare=sin(changing*PI/.29)+float(filling)*.82

	var aim=Basis(Vector3.RIGHT,pitch*.68-.42*prepare)
	var hand=base+aim*Vector3(.295,.024+.051*sin(t*2) if menu else .02+.028*cos(phase)*walking,-.398)
	if menu:hand=base+Vector3(.51,.037+.039*sin(t*2),-.269)
	elif slot==7:hand+=Vector3(.142,.044,.055)
	if slot==7:
		hand=arc.position(hand,base+Vector3(.586,.681,.037),base+Vector3(.547,.481,-.51),base+Vector3(.211,-.183,-.501))
		item.position=hand+Vector3(0,.143,-.019)
		item.visible=action<.33 and !filling
	else:
		item.basis=aim.scaled_local(Vector3.ONE*.81)
		item.position=base+aim*Vector3(.09,.04,-.411+action*.06)
	for j in [-1,1]:
		var suffix="L" if j<0 else "R"
		var swing=j*cos(phase)
		var upper=hip+Vector3(.163*j,0,0)
		var foot=Vector3(.224*j,.123,.02*j)+heading*swing*.22*walking
		foot.y+=maxf(0,j*sin(phase))*.143*walking
		foot+=Vector3(.049*j,.126+.065*j,-.141*j)*leap
		foot=foot.lerp(Vector3(.191*j,.137,-.334-.088*j),skid)
		var knee=bend(upper,foot,Vector3(.37*j,0,-1),.229)
		limb("Thigh"+suffix,upper,knee,.23)
		limb("Shin"+suffix,knee,foot,.217)
		var boot=meshes["Boot"+suffix]
		boot.position=foot
		boot.rotation=Vector3(.34*skid-.29*leap*j-.19*walking*maxf(0,j*sin(phase)),-.144*j,0)
		var shoulder=coat.position+torso*Vector3(.348*j,.369,0)
		if j>0 and slot==7:shoulder+=Vector3(.067,.149,0)*wind
		var palm=hand
		if slot!=7:
			palm=item.position+aim*(Vector3(.073,-.112,.093) if j==1 else Vector3(-.085,-.093,-.126))
		elif j<0:
			palm=base+Vector3(-.501,-.409+.104*walking,-.12-.16*walking*swing)
			palm+=Vector3(.163,.237,-.226)*wind
			if filling:palm=base+Vector3(-.067,-.12,-.388)
		if menu and j<0:palm=base+Vector3(-.487,-.328,-.217)
		var elbow=bend(shoulder,palm,Vector3(.62*j,-1,.17),.25)
		limb("Arm"+suffix,shoulder,elbow,.231)
		var wrist=palm.lerp(elbow,.24)
		limb("Cuff"+suffix,elbow,wrist,.194)
		var glove=meshes["Palm"+suffix]
		glove.position=palm
		# Local -Y follows the forearm. Local -Z is the thumb side.
		# In a relaxed arm it points forward, in a bent arm it points up.
		var along=(palm-elbow).normalized()
		var thumb=Vector3(0,-along.z,along.y).normalized()
		if thumb.length_squared()<.5:thumb=Vector3.UP
		var axis=(-along).cross(-thumb).normalized()
		glove.basis=Basis(axis,-along,axis.cross(-along)).orthonormalized()
