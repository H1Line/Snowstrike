extends RefCounted
var minds={}
# Accuracy in metres at close range plus angular error. One sample per throw.
const REACTION=[25,16,10]
const TURN_RATE=[3.5,4.8,6.1]
const SIDE_ERROR=[.55,.40,.29]
const SPREAD=[.095,.059,.037]
const LEAD=[.15,.38,.65]

func new_mind(p,tick):
	return {"path":[],"aim":Vector2.ZERO,"foe":0,"heal":false,"pos":p.position,
		"goal":p.position,"planned":false,"phase":-1,"retry":0,"avoid":0,"side":1.,
		"shots":-1,"ready":0,"tracking":Vector3.ZERO,"velocity":Vector3.ZERO,
		"last_move":tick,"escape":Vector3.ZERO,"holding":false,"offset":Vector3.ZERO,"until":0,"site":Vector3.INF}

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
	if m.holding or p.collect>0:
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

func can_collect(p,g,i):
	if i<0:return false
	var source=g.arena.level.piles[i] if g.arena.level and !g.arena.front else null
	if source and source.access not in [0,p.team+1]:return false
	var found=g.loot.drops.get(i,-1)
	if found<0:
		if g.loot.timers[i]>0:return false
		if source and source.kind=="item":found=source.item_id
	# A swap drops the previous item at the same spot. Never swap it back on the next tick.
	return found<0 or (p.owned.size()<3 and found not in p.owned)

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
	var item=p.owned.back()
	var request=0
	if p.available()<=0:
		if p.bag[p.kind]>0:request=8
		else:
			for k in [0,1,3,4,5,2]:
				if p.bag[k]>0:
					request=2+k
					break
	var pile=g.arena.drift_at(spot)
	if p.collect>=0 and can_collect(p,g,pile):request=1
	var phase=r.assault.phase if r.mode==3 else 0
	if turn%[18,12,8][level]==0 or !m.planned or m.phase!=phase:
		var best=100.0
		var goal=Vector3.ZERO
		var chosen=0
		var closest=100.0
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
			if g.snow.obscured(p.eye(),other.eye()):continue
			var cost=d*(.77 if other.uid==m.foe else 1.)
			if cost<best and d<36 and !space.intersect_ray(PhysicsRayQueryParameters3D.create(p.eye(),other.eye(),1)):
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
		elif p.kind==2:goal=g.arena.closest_drift(spot)
		if r.mode==1:
			goal=r.bases[team] if r.flags[1-team]==id else r.bases[1-team]
			if r.flags[team]!=0 and r.flags[1-team]!=id and g.players.has(r.flags[team]):goal=g.players[r.flags[team]].position
		elif r.mode==2 and rescue!=null:
			goal=rescue.position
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
		if p.bag.max()==0:
			var distance=INF
			for i in g.arena.drifts.size():
				var source=g.arena.drifts[i]
				if g.loot.types[i]!=0 or !g.arena.available_pile(i):continue
				var cost=spot.distance_to(source)+g.loot.timers[i]*p.motion.cfg.walk
				if cost<distance:
					goal=source
					distance=cost
		if !m.planned or m.phase!=phase or goal.distance_squared_to(m.goal)>.9:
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
		var gear=p.C.items[item]
		var target=m.tracking-p.eye()
		var dist=target.length()
		var travel=dist/gear.speed
		target+=m.velocity*travel*LEAD[level]
		target.y+=gear.gravity*travel*travel*.5
		if m.shots!=p.shots:
			m.shots=p.shots
			var width=SIDE_ERROR[level]+SPREAD[level]*dist
			m.aim=Vector2(randf_range(-width,width),randf_range(-width,width)*.62)
		target+=target.cross(Vector3.UP).normalized()*m.aim.x+Vector3.UP*m.aim.y
		look=target.normalized()
		if r.mode==0 and dist<9:
			walk=look.cross(Vector3.UP).normalized()*sin(turn*.032)+walk*(.3 if dist>5 else -.6)
	elif p.wind_ticks>0:flags|=128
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
		if throwing:flags|=16
	elif p.wind_ticks>0:flags|=128
	if request==1:walk=Vector3.ZERO
	walk=walk.rotated(Vector3.UP,-angle)
	return [g.tick,Vector2(walk.x,walk.z).limit_length(),angle,pitch,flags,item,request]
