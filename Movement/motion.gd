extends RefCounted

const JUMP = 1
const RUN = 2
const DUCK = 4
const DASH = 8
const FIRE = 16
const FILL = 32
const HELP = 64
const dt = 1.0 / 60
const tuning = preload("res://Movement/tuning.gd")
var ledge=preload("res://Movement/ledge.gd").new()
var transit=preload("res://Movement/transit.gd").new()
var cfg = tuning.new()
var slide := 0.0
const SLIDE_WINDOW_TICKS=90
var sprint_ticks:=0
var duck := false
var air_dash := true
var dash_ticks:=0
const DASH_COOLDOWN_TICKS=75
var dash_cooldown:=0
var prev := 0
var grace := 0.0
var jump_buffer:=0
var step_hit=KinematicCollision3D.new()
var step_floor=KinematicCollision3D.new()
var wall_cd := 0.0
var friction=1.
var accel=1.
var braking=1.
var ice := false
var landed := false
var landing_speed=0.
var jumped := false
var grounded := false
var slope := Vector3.UP
var wall := Vector3.ZERO

func pack():
	return [slide,duck,air_dash,prev,grace,wall_cd,ice,grounded,slope,wall,transit.pack(),friction,accel,braking,sprint_ticks,dash_ticks,dash_cooldown,landed,ledge.pack(),jump_buffer]

func restore(a):
	slide=a[0]
	duck=a[1]
	air_dash=a[2]
	prev=a[3]
	grace=a[4]
	wall_cd=a[5]
	ice=a[6]
	grounded=a[7]
	slope=a[8]
	wall=a[9]
	transit.restore(a[10])
	friction=a[11]
	accel=a[12]
	braking=a[13]
	sprint_ticks=a[14] if a.size()>14 else 0
	dash_ticks=a[15] if a.size()>15 else 0
	dash_cooldown=a[16] if a.size()>16 else 0
	landed=a[17] if a.size()>17 else false
	jump_buffer=a[19] if a.size()>19 else 0
	ledge.restore(a[18] if a.size()>18 else [0,0,false])

func tick(body:CharacterBody3D, cmd, slow:float):
	landing_speed=0.
	dash_ticks=maxi(0,dash_ticks-1)
	dash_cooldown=maxi(0,dash_cooldown-1)
	jump_buffer=maxi(0,jump_buffer-1)
	if ledge.frame:
		jump_buffer=0
		ledge.advance(body,self,cmd[4])
		return
	if body.has_meta("front") and transit.tick(body,cmd,slow):
		jump_buffer=0
		ledge.window=0
		sprint_ticks=0
		return
	var flags:int=cmd[4]
	var edge=flags & ~prev
	prev=flags
	var twice=ledge.request(flags,edge)
	# Keep a short tap made just before touchdown. Holding crouch alone never repeats it.
	if flags&128:jump_buffer=0
	elif flags&JUMP and (edge&JUMP or flags&ledge.PRESS) and !ledge.release:jump_buffer=6
	if twice and !transit.gliding and !duck and !(flags & DUCK) and transit.flight==0 and ledge.begin(body,cmd[2]):
		ledge.advance(body,self,flags)
		return
	var wish=Vector3(cmd[1].x,0,cmd[1].y).limit_length().rotated(Vector3.UP,cmd[2])
	var v=body.velocity
	var h=Vector3(v.x,0,v.z)
	var speed:float=cfg.sprint if flags & RUN else cfg.walk
	var down=bool(flags & DUCK)
	if duck and !down:
		down=body.test_move(body.global_transform,Vector3.UP*0.68, null, 0.001)
	if duck!=down:
		body.resize(down)
	duck=down
	slide=maxf(0,slide-dt) if duck else 0.0
	wall_cd=maxf(0,wall_cd-dt)
	jumped=false
	if grounded:
		# Chaining jumps must not bank the extra dash speed indefinitely.
		# Keep the momentum a normal slide jump can reach.
		if landed and !ice and flags&JUMP:
			h=h.limit_length((cfg.sprint+cfg.slide_boost)*1.08)
		air_dash=true
		grace=0.085
		var buffered=sprint_ticks>0 and !wish.is_zero_approx() and h.length()>1.
		var landing_slide=landed and down and h.length()>=cfg.walk-.05
		if landing_slide or (edge & DUCK and (h.length()>cfg.slide_min or buffered)):
			slide=cfg.slide_time
			var carry=maxf(h.length(),cfg.sprint*slow) if buffered else h.length()
			# Repeated duck presses cannot add another boost to existing slide speed.
			h=h.normalized()*maxf(carry,minf(carry+cfg.slide_boost,(cfg.sprint+cfg.slide_boost)*slow))
			sprint_ticks=0
	else:
		grace=maxf(0,grace-dt)
	sprint_ticks=maxi(0,sprint_ticks-1)
	# Held jump repeats hops until crouch takes priority. A fresh jump can still exit a slide.
	if !ledge.release and grace>0 and (jump_buffer>0 or (flags&JUMP and !duck)):
		v.y=cfg.jump
		if slide>0:
			h=h.normalized()*maxf(h.length(),minf(h.length()*1.08,(cfg.sprint+cfg.slide_boost)*1.08*slow))
			v.y+=0.7
		grace=0
		slide=0
		jumped=true
	elif !grounded and !transit.gliding and edge & JUMP and wall_cd<=0 and wall.length()>0.5 and transit.flight==0:
		h=h.slide(wall)+wall*cfg.wall_push
		wall_cd=0.33
		v.y=cfg.jump
		jumped=true
	if jumped:jump_buffer=0
	# Let a player walking uphill steer across the slope. Applying downhill
	# acceleration every tick here builds sideways speed even with W held.
	var uphill=ice and wish.dot(slope)<-.001
	if grounded and !jumped and (!ice or uphill) and slide<=0:
		var target=wish*(cfg.crouch if duck else speed)*slow
		# Preserve forward carry when leaving ice, a jump or a slide.
		var rate=cfg.ground_accel*accel
		if wish.is_zero_approx():rate=cfg.ground_brake*braking
		elif !duck and h.dot(wish)>target.length()+.01 and h.normalized().dot(wish)>.96:rate=cfg.carry_drag
		h=h.move_toward(target,rate*dt)
	elif transit.flight==0:
		if grounded and !jumped:
			h=h.move_toward(Vector3.ZERO,dt*(cfg.ice_drag if ice else cfg.slide_drag)*friction*(braking if wish.is_zero_approx() else 1.))
			h+=Vector3(slope.x,0,slope.z)*dt*cfg.slope_accel
		elif wall_cd<=0. and !wish.is_zero_approx() and h.length_squared()>.01:
			# Redirect momentum during hops. Opposite input still brakes instead of picking a turn side.
			var angle=h.signed_angle_to(wish,Vector3.UP)
			if absf(angle)<2.36:
				var turn=cfg.air_turn*dt*(1.65 if dash_ticks>0 else 1.)
				h=h.rotated(Vector3.UP,clampf(angle*.19,-turn,turn))
		var add=speed*slow-h.dot(wish)
		if add>0:
			h+=wish*minf(add,cfg.air_accel*dt*(accel if grounded else 1.))
	if (!grounded or jumped) and !transit.gliding and edge & DASH and air_dash and dash_cooldown==0:
		transit.flight=0
		h+=(wish if wish.length()>0 else Vector3.FORWARD.rotated(Vector3.UP,cmd[2]))*cfg.dash
		v.y=maxf(0,v.y)
		air_dash=false
		dash_ticks=12
		dash_cooldown=DASH_COOLDOWN_TICKS
	if transit.flight==0:h=h.limit_length(cfg.cap*slow)
	v.y=maxf(-40,v.y-cfg.gravity*dt)
	if transit.gliding:
		var dive=flags&DUCK
		h=Vector3(body.velocity.x,0,body.velocity.z).move_toward(wish*20.,dt*42.)
		v.y=maxf(v.y,-11. if dive else -2.)
	body.velocity=h+Vector3.UP*v.y
	if grounded and !jumped and h.length_squared()>1:
		var step=Vector3.UP*cfg.step_height
		var advance=h.normalized()*maxf(0.17,h.length()*dt)
		if body.test_move(body.global_transform,advance,step_hit):
			var normal=step_hit.get_normal()
			if normal.y>-.2 and normal.y<.7:
				var probe=h.normalized()*maxf(.38,advance.length())
				var raised=body.global_transform.translated(step)
				var climbed=false
				if !body.test_move(body.global_transform,step) and !body.test_move(raised,probe) and body.test_move(raised.translated(probe),-step,step_floor) and step_floor.get_normal().y>.72:
					var rise=cfg.step_height+step_floor.get_travel().y
					if rise>.015:
						body.global_position.y+=rise+.002
						climbed=true
				# At a wall keep the component parallel to it, including shallow approaches.
				if !climbed and absf(normal.y)<.2 and step_hit.get_travel().length()<.012:
					var side=normal.slide(Vector3.UP).normalized()
					if h.dot(side)<0:body.velocity-=side*h.dot(side)
	body.move_and_slide()
	landed=!grounded and body.is_on_floor()
	grounded=body.is_on_floor()
	if landed and !transit.gliding and !transit.flight:landing_speed=maxf(0.,-v.y)
	if grounded:transit.gliding=false
	if grounded and flags&RUN and !duck and !wish.is_zero_approx() and h.length()>cfg.slide_min:
		sprint_ticks=SLIDE_WINDOW_TICKS
	elif grounded and (duck or body.velocity.slide(Vector3.UP).length_squared()<.01):
		sprint_ticks=0
	if transit.flight>0:
		transit.flight=0 if grounded or body.is_on_wall() or body.is_on_ceiling() else transit.flight-1
	slope=body.get_floor_normal() if grounded else Vector3.UP
	wall=body.get_wall_normal().slide(Vector3.UP).normalized() if body.is_on_wall() else Vector3.ZERO
	ice=false
	friction=1.
	accel=1.
	braking=1.
	for i in body.get_slide_collision_count():
		var c=body.get_slide_collision(i)
		if grounded and c.get_normal().dot(slope)>.99:
			ice=c.get_collider().is_in_group("ice")
			if c.get_collider().has_meta("surface"):
				var floor_node=c.get_collider().get_meta("surface")
				friction=floor_node.friction/2.2
				accel=floor_node.acceleration/56.
				braking=floor_node.brake/168.
			break
