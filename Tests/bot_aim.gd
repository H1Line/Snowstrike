extends SceneTree
# Fixed positions in empty space. Run the normal bot decisions, release and contact tests.
func _initialize():run.call_deferred()
func run():
	var g=preload("res://MatchManager/match.gd").new()
	root.add_child(g)
	g.set_physics_process(false)
	g.host(0,false)
	g.joined(-1,"bot",1)
	var p=g.players[-1]
	var target=g.players[1]
	var fails=0
	var results=[]
	for difficulty in 3:
		g.difficulty=difficulty
		for distance in [4,10,20]:
			seed(3798+distance)
			g.bot_brain.minds.clear()
			p.spawn(Vector3(0,30,0),0)
			target.spawn(Vector3(0,30,-distance),PI)
			target.effects.times.clear()
			p.bag[0]=1000
			g.snow.balls.clear()
			await physics_frame
			await physics_frame
			var initial=p.shots
			var hits=0
			var reaction=-1
			for i in 18000:
				g.tick=i
				var c=g.bot_brain.think(p,g)
				p.yaw=c[2]
				p.pitch=c[3]
				p.equip(c)
				if p.shots-initial<120:p.throw_tick(c[4],g.snow)
				if reaction<0 and c[4]&16:reaction=i
				g.snow.step(1./60,g.get_world_3d().direct_space_state,g.players)
				if target.hp<100:
					hits+=1
					target.hp=100
				if p.shots-initial>=120 and g.snow.balls.is_empty():break
			print("AIM level=",difficulty," distance=",distance," hits=",hits," throws=",p.shots-initial," first_wind=",reaction)
			results.append(hits)
			if p.shots-initial!=120 or hits==120 or reaction<5:fails+=1
	if results[4]>60 or results[4]<12 or results[3]>90 or results[1]>=results[4] or results[4]>=results[7]:fails+=1
	print("FAILURES ",fails)
	quit(fails)
