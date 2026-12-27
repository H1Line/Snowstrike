extends RefCounted
var minds={}
const PRIMARY=[1,3,4,5,6,8]

func loadout(index):
	return [[PRIMARY[index%PRIMARY.size()],0 if index%2==0 else 2],[]]

func weapon(p,distance):
	var primary=p.C.at_slot(p.owned,2)
	var backup=p.C.at_slot(p.owned,3)
	if primary<0:return backup if backup>=0 else 7
	if backup<0:return primary
	# Don't interrupt a reload. Use hysteresis when a target crosses the range boundary.
	if p.refill>0:return p.slot
	if p.stock[primary]==0 and p.stock[backup]>0:return backup
	if p.stock[backup]>0:
		if primary==3 and distance>(13 if p.slot==backup else 16):return backup
		if primary!=3 and distance<(8 if p.slot==backup else 6):return backup
	return primary
# Accuracy in metres at close range plus angular error. One sample per throw.
const REACTION=[36,24,16]
const TURN_RATE=[3.,4.1,5.4]
const SIDE_ERROR=[.88,.65,.46]
const SPREAD=[.14,.09,.057]
const LEAD=[.10,.28,.50]
const RECOVER=[10,7,4]

func new_mind(p,tick):
	return {"path":[],"aim":Vector2.ZERO,"foe":0,"heal":false,"pos":p.position,
		"goal":p.position,"planned":false,"phase":-1,"retry":0,"avoid":0,"side":1.,
		"shots":-1,"ready":0,"tracking":Vector3.ZERO,"velocity":Vector3.ZERO,
		"pad":null,"in_transit":false,"next_wire":0,"next_pad":0,"slide_until":0,"detour_until":0,"detour":Vector3.ZERO,
		"alternate":p.uid%2==0,"maneuver":tick+randi_range(17,70),"last_move":tick,"escape":Vector3.ZERO,"holding":false,"offset":Vector3.ZERO,"until":0,"site":Vector3.INF}

func update_path(m,grid,spot,goal):
	m.path=[]
	if grid.region.has_area():
		var start=nearest_cell(grid,spot)
		var end=nearest_cell(grid,goal)
		if start!=end:m.path=grid.get_id_path(start,end).slice(1)
	m.planned=true

func steer(m,p,g,flags):
	var spot=p.position
	var dest=m.goal
	while !m.path.is_empty():
		var cell=m.path[0]
		var point=Vector3(cell.x,spot.y,cell.y)
		if spot.distance_to(point)>.52:
			dest=point
			break
		m.path.pop_front()
	var delta=Vector3(dest.x-spot.x,0,dest.z-spot.z)
	var distance=delta.length()
	var final=m.path.size()<=1
	m.holding=final and distance<(.98 if m.holding else .48)
	if m.holding:
		m.last_move=g.tick
		m.pos=spot
		m.avoid=0
		m.retry=0
		if m.holding:return [Vector3.ZERO,flags]
	var walk=delta.normalized()
	if final and distance<2.2:
		flags&= ~2
		walk*=clampf((distance-.35)/1.4,0.,1.)
	# Rebuild only after losing ground, then commit to one side of the obstruction.
	if g.tick-m.last_move>=36:
		var moved=Vector2(spot.x-m.pos.x,spot.z-m.pos.z).length()
		if moved<.65 and distance>.65:
			m.retry+=1
			m.planned=false
			if m.retry%2==1:m.side=1. if p.uid%2==0 else -1.
			else:m.side*=-1.
			m.escape=(walk*.35+walk.cross(Vector3.UP)*m.side).normalized()
			m.avoid=g.tick+22
			if p.motion.grounded:flags|=1
		else:m.retry=0
		m.last_move=g.tick
		m.pos=spot
	if g.tick<m.avoid:
		walk=m.escape
	elif g.tick==m.avoid:m.planned=false
	return [walk,flags]

func nearest_cell(grid,v):
	var center=Vector2i(clampi(roundi(v.x),grid.region.position.x,grid.region.end.x-1),clampi(roundi(v.z),grid.region.position.y,grid.region.end.y-1))
	for r in range(5):
		for x in range(-r,r+1):
			for z in range(-r,r+1):
				var at=center+Vector2i(x,z)
				if grid.is_in_boundsv(at) and !grid.is_point_solid(at):return at
	return Vector2i.ZERO

func district_goal(p,g,m,foe):
	var assault=g.rules.assault
	var map=g.arena.level
	var grid=g.arena.grid
	var sites=[]
	for i in assault.status.size():
		if assault.eligible(assault.current().zones[i]):sites.append(i)
	if sites.is_empty():return p.position
	# Keep a stable pair on each flank across respawns. Death counts used to
	# send every member of a team to the same already-secured location.
	var rank=0
	for mate in g.players.values():
		if mate.team==p.team and mate.uid<0 and mate.uid>p.uid:rank+=1
	var index=sites[(rank+p.team)%sites.size()]
	if sites.size()==2 and rank==0:
		# The mobile player pushes the weaker front or retakes the larger loss.
		var gap=assault.progress[sites[0]]-assault.progress[sites[1]]
		var taking=(p.team==assault.attack)!=(assault.phase==assault.Phase.COUNTER)
		if absf(gap)>.30:
			index=sites[1 if (gap>0)==taking else 0]
		else:
			for previous in sites:
				if m.site==assault.current().zones[previous].center():index=previous
	var zone=assault.current().zones[index]
	var center=zone.center()
	if m.site!=center:
		m.site=center
		m.until=0
		m.pad=null
		m.avoid=0
		m.retry=0
		m.planned=false
	var travel=p.motion.transit
	if travel.flight>0 or travel.active>=0:
		m.pad=null
		m.until=0
		return m.goal
	if m.pad:
		if m.retry>=2 or g.tick>=m.until or p.position.y>1.:
			m.pad=null
			m.until=0
		else:return m.pad.global_position
	if g.tick<m.until and !m.holding and m.retry<2:return m.goal
	m.retry=0
	var inside=index in map.occupied(p.position)
	var bounds=zone.box_size*.5
	var anchor=center
	if foe and inside and index in map.occupied(foe.position):
		anchor=center.lerp(foe.position,.55)
	# Take different lanes, then rotate around the fight rather than idling on a flag.
	var angle=randf_range(-PI,PI)
	var mark=anchor+Vector3(cos(angle)*bounds.x,0,sin(angle)*bounds.z)*(.66 if inside else .47)
	var goal=nearest_cell(grid,mark)
	m.until=g.tick+randi_range(132,244)
	if m.next_pad<=g.tick and p.position.y<1. and (inside or rank%2==0):
		m.next_pad=g.tick+randi_range(370,630)
		var best=INF
		for pad in map.pads:
			if pad.section!=assault.sector or !pad.enabled or pad.global_position.y>1. or !pad.landing:continue
			if index not in map.occupied(pad.landing.global_position):continue
			var cell=Vector2i(roundi(pad.global_position.x),roundi(pad.global_position.z))
			if grid.is_point_solid(cell):continue
			var cost=p.position.distance_to(pad.global_position)+pad.landing.global_position.distance_to(anchor)*.32+randf_range(0,8)
			if cost<best:
				best=cost
				m.pad=pad
		if m.pad:
			m.until=g.tick+clampi(int(best*13.),200,680)
			return m.pad.global_position
	return Vector3(goal.x,0,goal.y)

func district_move(p,g,m,walk,flags,aiming):
	var motion=p.motion
	var ride=motion.transit
	if ride.active>=0 or ride.flight>0:
		m.in_transit=true
		m.last_move=g.tick
		return [Vector3.ZERO,0]
	if m.in_transit or motion.landed:
		m.in_transit=false
		m.planned=false
		m.last_move=g.tick
		m.pad=null
	if motion.grounded and g.tick>=m.next_wire and ride.ride_delay<=0 and ride.near_line(p.position)>=0:
		m.next_wire=g.tick+540
		return [Vector3.ZERO,64]
	if p.position.y>1.5 and motion.grounded:
		# The 2D grid below an elevated bot can be inside a building.
		for i in p.get_slide_collision_count():
			var surface=p.get_slide_collision(i)
			if surface.get_normal().y<.7:continue
			var bridge=surface.get_collider()
			if bridge.scene_file_path not in ["res://Maps/District/Rope.tscn","res://Maps/District/Tube.tscn"]:continue
			# Commit to an exit and recenter on the narrow deck before steering off it.
			var at=bridge.to_local(p.position)
			var direction=1. if bridge.to_local(m.goal).x>=0. else -1.
			if g.tick>=m.get("cross_until",0) or m.get("bridge")!=bridge:
				m.bridge=bridge
				m.across=direction
				m.cross_until=g.tick+75
			# Continue to the platform centre so the next steering update cannot
			# reverse across the seam between the bridge and the tower.
			m.detour=bridge.global_basis.x*m.across
			m.detour_until=g.tick+15
			return [(m.detour-bridge.global_basis.z*at.z).normalized(),2]
		walk=(m.goal-p.position).slide(Vector3.UP).normalized()
		if g.tick>=m.detour_until and p.test_move(p.global_transform,walk*1.35):
			# Find the open side of a catwalk instead of jumping against its railing.
			for angle in [.65,-.65,1.3,-1.3,1.95,-1.95,2.6,-2.6,PI]:
				var way=walk.rotated(Vector3.UP,angle)
				if !p.test_move(p.global_transform,way*2.):
					m.detour=way
					m.detour_until=g.tick+19
					break
		if g.tick<m.detour_until:
			return [m.detour,flags & ~1]
	if g.tick<m.slide_until:
		flags|=4
	elif motion.grounded and g.tick>=m.maneuver and walk.length()>.8 and p.velocity.length()>5.6:
		var forward=walk.normalized()
		if !p.test_move(p.global_transform,forward*2.7):
			m.maneuver=g.tick+randi_range(78,154)
			if (aiming or m.alternate) and motion.dash_cooldown==0:
				flags|=1
				if !p.test_move(p.global_transform,forward*6.):flags|=8
			else:
				m.slide_until=g.tick+22
				flags|=4
			m.alternate=!m.alternate
	return [walk,flags]

func think(p,g):
	var id=p.uid
	if !minds.has(id):minds[id]=new_mind(p,g.tick)
	var m=minds[id]
	var r=g.rules
	var grid=g.arena.grid
	var level=g.difficulty
	var space=g.get_world_3d().direct_space_state
	var turn=g.tick-id*17
	var team=p.team
	var spot=p.position
	var flags=2
	var item=p.slot
	var request=0
	var district=r.mode==3 and g.arena.level.has_meta("district")
	var phase=r.assault.phase if r.mode==3 else 0
	if turn%[18,12,8][level]==0 or !m.planned or m.phase!=phase:
		var best=100.0
		var goal=Vector3.ZERO
		var chosen=0
		var closest=INF if r.mode==r.MEGA else 100.0
		var rescue=null
		for other in g.players.values():
			if other==p:continue
			var d=spot.distance_to(other.position)
			var ally=other.team==team
			if other.hp<=0:
				if ally and r.mode==2 and (rescue==null or d<spot.distance_to(rescue.position)):rescue=other
				continue
			if !ally and d<closest:
				goal=other.position
				closest=d
			if ally and (other.hp>80 or p.kind!=2):continue
			if !ally and p.kind==2:continue
			var cost=d*(.77 if other.uid==m.foe else 1.)
			if d>=36 or cost>=best or g.snow.obscured(p.eye(),other.eye()):continue
			if !space.intersect_ray(PhysicsRayQueryParameters3D.create(p.eye(),other.eye(),1)):
				chosen=other.uid
				best=cost
		if chosen!=m.foe:
			m.ready=g.tick+REACTION[level]+randi_range(0,5)
			m.shots=-1
			if p.wind_ticks>0:flags|=128
		m.foe=chosen
		m.heal=chosen!=0 and g.players[chosen].team==team
		if chosen!=0:
			var observed=g.players[chosen]
			goal=observed.position
			m.tracking=observed.eye()-Vector3.UP*.38
			m.velocity=observed.velocity
		if r.mode==1:
			goal=r.bases[team] if r.flags[1-team]==id else r.bases[1-team]
			if r.flags[team]!=0 and r.flags[1-team]!=id and g.players.has(r.flags[team]):goal=g.players[r.flags[team]].position
		elif r.mode==2 and rescue!=null:
			goal=rescue.position
		elif district:
			goal=district_goal(p,g,m,g.players.get(chosen))
		elif r.mode==3:
			var site=r.point(id)
			var pair=(absi(id)-1)>>1
			var flank=pair in [2,3]
			var side=-1. if team==r.assault.attack else 1.
			# One pair per site takes a wider angle instead of stacking on the flag.
			var reach=4.6 if flank else 2.2
			if flank and side>0 and r.assault.phase!=r.assault.Phase.COUNTER:
				reach=5.1
			var approach=sin(id*2.4)*1.3
			var mark=site+Vector3(side*cos(approach),0,sin(approach))*reach
			# When the fight is behind cover, check the centre instead of
			# waiting on opposite sides of a wall for the entire contest.
			var s=r.assault
			var index=s.sectors[s.sector].find(site)
			if chosen==0 and s.status[index]==s.CONTESTED and spot.distance_to(site)<7.:
				mark=site
			# Keep the depot exits covered. Further into the map, rotate
			# one of the guards back if the objective is nearly taken.
			elif pair==3 and side>0 and s.sector>0 and s.progress[index]>.85:
				mark=site
			# Move within the objective while fighting instead of pivoting on a single cell.
			if m.site!=site:
				m.site=site
				m.until=0
			if (chosen!=0 or m.holding or turn<m.until) and spot.distance_to(site)<7.:
				if turn>=m.until:
					var lateral=randf_range(1.1,3.2)*(-1. if m.offset.z>0 else 1.)
					m.offset=Vector3(side*randf_range(.4,3.6),0,lateral)
					m.until=turn+randi_range(115,210)
				mark=site+m.offset
			if grid.region.has_area():
				var cell=nearest_cell(grid,mark)
				goal=Vector3(cell.x,0,cell.y)
			else:
				goal=mark if g.arena.level.within(mark) and index in g.arena.level.occupied(mark) else site
		elif r.mode==4:goal=r.point(id)+Vector3(cos(id),0,sin(id))*1.6
		if r.mode==r.MEGA and closest>85:
			goal=Vector3(id%5*5,0,id%3*5)
		# Far targets do not need a full path search for every one-metre change.
		var repath=16. if r.mode==r.MEGA and spot.distance_squared_to(goal)>900. else .9
		if !m.planned or m.phase!=phase or goal.distance_squared_to(m.goal)>repath:
			if m.phase!=phase:
				m.avoid=0
				m.last_move=g.tick
				m.pos=spot
			m.goal=goal
			m.phase=phase
			update_path(m,grid,spot,goal)
	var steering=steer(m,p,g,flags)
	var walk=steering[0]
	flags=steering[1]
	var look=walk
	var rival=g.players.get(m.foe)
	var aiming=rival and rival.hp>0 and m.heal==(p.kind==2)
	if aiming:
		item=weapon(p,spot.distance_to(rival.position))
		var gear=p.C.items[item]
		var target=m.tracking-p.eye()
		var dist=target.length()
		var travel=dist/gear.speed
		target+=m.velocity*travel*LEAD[level]
		target.y+=gear.gravity*travel*travel*.5
		if m.shots!=p.shots:
			if m.shots>=0:
				m.ready=g.tick+ceili(p.cool*60.)+RECOVER[level]+randi_range(0,4)
			m.shots=p.shots
			var width=SIDE_ERROR[level]+SPREAD[level]*dist
			if !p.motion.grounded or p.motion.slide>0:width*=1.25
			m.aim=Vector2(randf_range(-width,width),randf_range(-width,width)*.62)
		target+=target.cross(Vector3.UP).normalized()*m.aim.x+Vector3.UP*m.aim.y
		look=target.normalized()
		if r.mode==0 and dist<9:
			walk=look.cross(Vector3.UP).normalized()*sin(turn*.032)+walk*(.3 if dist>5 else -.6)
	else:
		if p.wind_ticks>0:flags|=128
		if item!=7 and p.refill<=0 and p.stock[item]<p.C.items[item].capacity*.45:request=8
	if r.mode==2:
		flags|=64
		if spot.distance_to(m.goal)<1.9:walk=Vector3.ZERO
	var desired=atan2(-look.x,-look.z) if !look.is_zero_approx() else p.yaw
	var elevation=clampf(asin(clampf(look.y,-1,1)),-1.47,1.47)
	var rate=TURN_RATE[level]/60.
	var angle=wrapf(rotate_toward(p.yaw,desired,rate),-PI,PI)
	var pitch=move_toward(p.pitch,elevation,rate)
	if aiming and g.tick>=m.ready and absf(angle_difference(angle,desired))<.055 and absf(elevation-pitch)<.055 and spot.distance_squared_to(rival.position)<1024:
		var throwing=p.wind_ticks<10+level*14 if item==7 else turn%10<6+level*2
		# A target can disappear between the last observation and release.
		if (item!=7 or !throwing) and (g.snow.obscured(p.eye(),rival.eye()) or space.intersect_ray(PhysicsRayQueryParameters3D.create(p.eye(),rival.eye(),1))):
			flags|=128
			m.foe=0
		elif throwing:flags|=16
	elif p.wind_ticks>0:flags|=128
	if district or r.mode==r.MEGA:
		var action=district_move(p,g,m,walk,flags,aiming)
		walk=action[0]
		flags=action[1] | (flags & (16|128))
	walk=walk.rotated(Vector3.UP,-angle)
	return [g.tick,Vector2(walk.x,walk.z).limit_length(),angle,pitch,flags,item,request]
