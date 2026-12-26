extends SceneTree
# Standard hand throw across the flat lane of the practice arena.
var snow=preload("res://Snowballs/simulation.gd").new()
var hit_count=0
var people={}
func _initialize():
	run.call_deferred()

func run():
	var arena=preload("res://Maps/arena.gd").new()
	root.add_child(arena)
	arena.build(3)
	for id in [1,2]:
		var p=preload("res://Player/player.tscn").instantiate()
		root.add_child(p)
		p.uid=id
		p.team=id-1
		people[id]=p
	var a=people[1]
	var b=people[2]
	var space=arena.get_world_3d().direct_space_state
	snow.hit.connect(func(victim,_amount,from,_headshot):
		if victim==b and from==1:hit_count+=1)
	var item=a.C.items[7]
	var chosen=item.speed
	var ok=false
	for params in [[22,14],[32,11],[40,9],[46,9],[52,8],[chosen,item.gravity]]:
		item.speed=params[0]
		item.gravity=params[1]
		hit_count=0
		var longest=0
		for gap in [8,14,20,26]:
			for speed in [-5.0,5.0]:
				a.reset_kit()
				a.spawn(Vector3(-8,.055,0),-PI/2)
				b.spawn(a.position+Vector3.RIGHT*gap,0)
				b.effects.times.clear()
				# Constant shoulder-height throw, lead by 90% of expected travel.
				a.yaw-=atan(speed*.9/item.speed)
				await physics_frame
				snow.launch(a)
				var state=snow.snapshot()
				if state.size()!=1 or state.values()[0].size()!=3 or absf(state.values()[0][2].length()-item.speed)>.01:
					quit(2)
					return
				for frame in 100:
					b.position.z+=speed/60.0
					await physics_frame
					snow.step(1./60,space,people)
					if snow.balls.is_empty():
						longest=maxi(longest,frame+1)
						break
				snow.balls.clear()
		print("SPEED ",params," moving hits ",hit_count,"/8. Last contact frame ",longest)
		ok=hit_count>=6 and longest<=42
	quit(0 if ok else 1)
