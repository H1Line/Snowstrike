extends SceneTree
var fails=0
var p
func _initialize():run.call_deferred()
func check(ok,label):
	if !ok:fails+=1
	print("PASS " if ok else "FAIL ",label)
func move(n,keys=0):
	for j in n:
		p.move_local([0,Vector2.ZERO,0.,0.,keys,7,0])
		await physics_frame
func run():
	var g=preload("res://MatchManager/match.gd").new()
	g.assault_map=preload("res://Maps/Neighbourhood.tscn")
	root.add_child(g)
	g.set_physics_process(false)
	g.chosen_mode=3
	g.host(0,false)
	await physics_frame
	await physics_frame
	var level=g.arena.level
	var grid=g.arena.grid
	p=g.players[1]
	var a=g.rules.assault
	check(level.errors.is_empty() and level.sections.size()==4 and level.gates.size()==9,"district layout")
	var space=g.get_world_3d().direct_space_state
	var query=PhysicsShapeQueryParameters3D.new()
	query.shape=CapsuleShape3D.new()
	query.shape.radius=.34
	query.shape.height=1.8
	query.collision_mask=1
	for i in 4:
		level.activate(i,-1)
		var sector=level.sections[i]
		check(sector.zones.size()==2,"location count "+str(i))
		for index in sector.zones.size():
			var zone=sector.zones[index]
			for sign_x in [-1,1]:
				for sign_z in [-1,1]:
					var edge=zone.position+Vector3(sign_x*.42,0,sign_z*.42)*zone.box_size
					var at=sector.to_global(edge)
					check(level.occupied(at)==[index] and level.occupied(at+Vector3.UP*9.)==[index],"location edge "+zone.name+str(at))
		var goals=[]
		for zone in sector.zones:
			var cell=g.bot_brain.nearest_cell(grid,zone.center())
			var site=Vector3(cell.x,0,cell.y)
			check(level.occupied(site)==[goals.size()] and level.within(site) and !grid.is_point_solid(cell),"objective "+zone.name)
			goals.append(cell)
		var reached=0
		for spawn in sector.starts[0]+sector.starts[1]:
			var pos=spawn.global_position
			query.transform=Transform3D(Basis.IDENTITY,pos+Vector3.UP*.9)
			var start=Vector2i(pos.x,pos.z)
			if level.within(pos) and level.occupied(pos).is_empty() and space.intersect_shape(query,1).is_empty() and goals.all(func(goal):return !grid.get_id_path(start,goal).is_empty()):reached+=1
			else:print("BLOCKED ",spawn.get_path()," ",pos)
		check(reached==10,"free spawns with routes "+str(i))
		if i>0:
			level.activate(i,i-1)
			var old=g.bot_brain.nearest_cell(grid,level.sections[i-1].zones[0].center())
			for gate in level.gates:
				if gate.other!=i:continue
				var entry=Vector2i(gate.global_position.x,gate.global_position.z)
				check(!gate.visible and !grid.get_id_path(old,entry).is_empty() and goals.all(func(goal):return !grid.get_id_path(entry,goal).is_empty()),"transition "+str(entry))
	level.activate(1,-1,0)
	var threshold=Vector3(-80.01964,.01,29.25892)
	check(level.within(threshold) and level.needs_exit(threshold),"keep doorway open until capsule clears")
	check(!level.needs_exit(threshold+Vector3.RIGHT*2),"clear of doorway")
	level.activate(0,-1)
	check(level.find_children("Supply*","Node3D",true,false).is_empty(),"no supply piles")
	for zip in level.lines:
		level.activate(zip.section,-1)
		var pts=zip.points()
		for j in 2:
			p.spawn(pts[j]+Vector3.UP*.08,0)
			await move(9)
			await move(2,64)
			var engaged=p.motion.transit.active>=0
			await move(203,64)
			check(engaged and p.motion.transit.active<0 and p.motion.grounded and p.position.distance_to(pts[1-j])<.65 and level.within(p.position),"zip "+zip.name+" "+str(j)+" "+str(p.position))
			var wire=zip.cable()
			var middle=wire[0].lerp(wire[1],.5)
			p.spawn(middle-Vector3.UP*4.,0)
			var sight=(middle.lerp(wire[1-j],.22)-p.eye()).normalized()
			var grab=[1,Vector2.ZERO,atan2(-sight.x,-sight.z),asin(sight.y),p.motion.transit.GRAB,7,0]
			p.move_local(grab)
			var snap=p.motion.pack()
			p.motion=p.motion.get_script().new()
			p.motion.restore(snap)
			check(p.motion.transit.active>=0 and p.motion.transit.target==1-j and absf(p.motion.transit.mount_fraction-.5)<.02,"grab middle "+zip.name+" "+str(j))
			await move(150)
			check(p.motion.transit.active<0 and p.motion.grounded and p.position.distance_to(pts[1-j])<.65,"from wire to roof "+zip.name+" "+str(j))
	var line=level.lines[0]
	var wire=line.cable()
	var middle=wire[0].lerp(wire[1],.5)
	var sight=Vector3(0,1,-1).normalized()
	level.activate(0,-1)
	p.spawn(middle-sight*15.-Vector3.UP*1.57,0)
	check(p.motion.transit.aimed_wire(p,0.,PI/4).is_empty(),"wire out of reach")
	p.spawn(middle-sight*5.-Vector3.UP*1.57,0)
	check(!p.motion.transit.aimed_wire(p,0.,PI/4).is_empty(),"clear wire in reach")
	p.move_local([1,Vector2.RIGHT,0.,PI/4+.035,p.motion.transit.GRAB|1,7,0])
	check(p.motion.transit.active==0,"jump and F board together on a glancing aim")
	p.spawn(middle-sight*5.-Vector3.UP*1.57,0)
	var blocker=g.arena.box(middle-sight*2.,Vector3(4.,.2,3.))
	await physics_frame
	await physics_frame
	check(p.motion.transit.aimed_wire(p,0.,PI/4,true).is_empty(),"solid cover blocks grab")
	blocker.queue_free()
	await physics_frame
	p.spawn(Vector3(middle.x,.06,middle.z+7.),0)
	await move(6)
	for i in 20:
		p.move_local([0,Vector2.UP,0.,0.,2 if i<15 else 4,7,0])
		await physics_frame
	var angle=atan2(middle.y-p.eye().y,p.eye().z-middle.z)
	check(p.motion.slide>0 and p.velocity.z < -8.,"sliding towards wire")
	p.move_local([0,Vector2.UP,0.,angle,4|p.motion.transit.GRAB,7,0])
	await move(3)
	check(p.motion.transit.active==0 and !p.motion.duck and p.motion.slide==0,"slide to wire and stand on release")
	var park_pad=level.pads.filter(func(pad):return pad.section==2)[0]
	level.activate(park_pad.section,-1)
	p.spawn(park_pad.global_position+Vector3.UP*.08,0)
	await move(102,64)
	check(p.motion.transit.active>=0 and level.lines[p.motion.transit.active].section==2,"hold E from pad to park zipline")
	var park_line=level.lines[p.motion.transit.active] if p.motion.transit.active>=0 else line
	p.spawn(park_pad.global_position+Vector3.UP*.08,0)
	await move(21)
	var aim=(park_line.cable()[0].lerp(park_line.cable()[1],.86)-p.eye()).normalized()
	check(p.motion.transit.flight>0,"launched above park")
	p.move_local([0,Vector2.ZERO,atan2(-aim.x,-aim.z),asin(aim.y),p.motion.transit.GRAB,7,0])
	await move(5)
	check(p.motion.transit.active>=0 and p.motion.transit.flight==0,"F from pad to park zipline")
	for pad in level.pads:
		level.activate(pad.section,-1)
		var destination=pad.landing.global_position
		for i in 9:
			var offset=Vector3.ZERO if i==0 else Vector3.LEFT.rotated(Vector3.UP,i*TAU/8.)*1.18
			p.spawn(pad.global_position+Vector3.UP*.08+offset,0)
			var launched=false
			var stick=Vector2.ZERO if offset==Vector3.ZERO else Vector2(-offset.x,-offset.z).normalized()
			for tick in 175:
				p.move_local([0,stick,0.,0.,2,7,0])
				await physics_frame
				if p.motion.transit.flight>0:launched=true
				if launched and p.motion.grounded:break
			check(launched and p.motion.grounded and p.position.distance_to(destination)<.65 and level.within(p.position),"landing "+pad.name+" "+str(offset)+" at "+str(p.position))
	var geometry=level.get_node("Geometry")
	check(geometry.find_children("Pallets*").is_empty(),"no roof-high pallets")
	# Side probes hit the full snow fill below the thin walking surface.
	for bank in geometry.find_children("*","StaticBody3D",true,false):
		if !bank.has_node("Embankment"):continue
		var wall=bank.name.begins_with("Steps540")
		var stairs=bank.name.begins_with("Steps300")
		var depth=12. if wall else (7. if stairs else 8.)
		var rise=5.4 if wall else (3. if stairs else 3.4)
		var sealed=true
		for side in [-1,1]:
			for t in [.35,.58,.86]:
				var at=Vector3(0.,t*rise*.45,(.5-t)*depth)
				var probe=PhysicsRayQueryParameters3D.create(bank.to_global(at+Vector3.RIGHT*side*1.72),bank.to_global(at),1)
				probe.hit_from_inside=true
				if space.intersect_ray(probe).get("collider")!=bank:sealed=false
		check(sealed,"solid incline "+bank.name)
		if !wall and !stairs:continue
		var section=3 if wall else 2
		level.activate(section,-1)
		p.spawn(bank.to_global(Vector3(0,.05,depth*.5+.7)),0)
		await move(4)
		var forward=-bank.global_basis.z
		for i in 200:
			p.move_local([0,Vector2(forward.x,forward.z),0.,0.,2,7,0])
			await physics_frame
			if bank.to_local(p.position).z< -depth*.5-.85:break
		check(p.position.y>=rise-.12 and bank.to_local(p.position).z< -depth*.5-.8,"clear top "+bank.name+" "+str(p.position))
	var climbs=0
	for stairs in geometry.find_children("*","StaticBody3D",true,false):
		var length=0.
		var roof=0.
		if stairs.name.begins_with("PloughBank"):
			length=8.
			roof=3.41
		elif stairs.name.begins_with("ServiceDeck"):
			length=9.
			roof=5.16
		elif stairs.name.begins_with("FireEscape"):
			length=12.6
			roof=7.16
		else:continue
		climbs+=1
		var start=stairs.to_global(Vector3(0,.05,length*.5+.7))
		var uphill=-stairs.global_basis.z
		p.spawn(start,0)
		await move(5)
		var feet=preload("res://Audio/mixer.gd").Footfalls.new()
		var footstep_count=0
		var false_landings=0
		for tick in 180:
			p.move_local([0,Vector2(uphill.x,uphill.z),0.,0.,2,7,0])
			var sound=feet.sample(p,1./60)
			if sound=="step":footstep_count+=1
			if sound in ["jump","land"]:false_landings+=1
			await physics_frame
			if roof>7 and stairs.to_local(p.position).z < -length*.5+1.:uphill=-stairs.global_basis.x
			var finished=stairs.to_local(p.position).x < -1.9 if roof>7 else stairs.to_local(p.position).z < -length*.5-.55
			if finished:break
		check(p.position.y>roof-.1 and p.motion.grounded and (stairs.to_local(p.position).x < -1.8 if roof>7 else stairs.to_local(p.position).z < -length*.5-.45),"climb "+stairs.name+" "+str(p.position))
		check(footstep_count in range(2,8) and false_landings==0,"climb audio "+stairs.name+" steps "+str(footstep_count)+" impacts "+str(false_landings))
	check(climbs==6,"six yard approaches")
	level.activate(1,-1)
	for route in [[[15,-17],[15,12],[-24,12],[-24,20]],[[18.33,-31],[18.33,-40],[-5.33,-40],[-5.33,-26.5]]]:
		var origin=level.sections[1].global_position+Vector3(0,0,-9)
		p.spawn(origin+Vector3(route[0][0],5.22,route[0][1]),0)
		await move(7)
		for point in route.slice(1):
			var goal=origin+Vector3(point[0],5.16,point[1])
			for i in 420:
				var delta=goal-p.position
				if delta.length()<.28:break
				p.move_local([0,Vector2(delta.x,delta.z).normalized(),0.,0.,2,7,0])
				await physics_frame
			check(p.position.distance_to(goal)<.3 and p.motion.grounded,"mains "+str(point)+" at "+str(p.position))
	print("FAILURES ",fails)
	quit(fails)
