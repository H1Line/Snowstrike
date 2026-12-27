extends SceneTree
const C=preload("res://Inventory/catalog.gd")
const Body=preload("res://Player/player.tscn")
var sim=preload("res://Snowballs/simulation.gd").new()
var failures=0
var players={}
var space
var p
var enemy
var impacts=[]

func _initialize():run.call_deferred()

func check(ok,label):
	if !ok:
		failures+=1
		print("FAIL ",label)

func spawn(id,team,point):
	var body=Body.instantiate()
	root.add_child(body)
	body.uid=id
	body.team=team
	body.configure([[8,C.GUIDED,C.ROCKET],[1,6,7,8,9,10]])
	body.spawn(point,0.)
	body.effects.times.clear()
	players[id]=body
	return body

func tick(count):
	for i in count:sim.step(1./60.,space,players)

func fire(k):
	p.switch_to(7)
	p.cool=0.
	p.select_ammo(k)
	p.bag[k]=2
	check(sim.launch(p),"launch "+str(k))

func run():
	var arena=preload("res://Maps/arena.gd").new()
	root.add_child(arena)
	arena.box(Vector3(0,-1,0),Vector3(50,2,50))
	arena.box(Vector3(0,2,-7),Vector3(18,4,.4))
	p=spawn(1,0,Vector3.UP*.04)
	enemy=spawn(2,1,Vector3(0,.04,-4))
	await physics_frame
	space=root.world_3d.direct_space_state
	sim.hit.connect(func(target,amount,_owner,_head):target.hp=maxi(0,target.hp-amount))
	sim.impact.connect(func(pos,k,_surface):impacts.append([pos,k]))
	check(p.owned==[7,8,9,13,10] and p.kinds==[1,6,7,8,9],"loadout and wheel cap")
	p.equip([1,Vector2.ZERO,0.,0.,0,7,C.select_kind(1)])
	p.equip([2,Vector2.ZERO,0.,0.,0,7,C.select_kind(C.GRENADE)])
	p.equip([3,Vector2.ZERO,0.,0.,0,8,C.select_kind(C.TRANSFER)])
	check(p.hand_kind==C.GRENADE and p.kind==1 and p.choices()==[1,6] and p.refill==0,"keep hand and filter magazine")
	p.switch_to(C.GUIDED)
	check(p.choices()==[1,6,7],"guided exception")
	p.switch_to(7)
	check(p.kind==C.GRENADE,"return to grenade")
	var copy=Body.instantiate()
	root.add_child(copy)
	copy.receive(p.pack())
	copy.switch_to(8)
	check(copy.kind==1 and copy.hand_kind==C.GRENADE,"network snapshot preserves both selections")
	copy.free()
	p.bag[C.GRENADE]=0
	p.equip([4,Vector2.ZERO,0.,0.,0,7,0])
	check(p.kind==0 and p.ammo_kind==1,"empty grenade keeps weapon ammo")
	for k in C.GRENADES+[C.TRANSFER,C.STONE]:
		p.switch_to(8)
		p.kind=k
		p.cool=0.
		p.bag[k]=1
		check(!sim.launch(p) and p.bag[k]==1,"reject invalid magazine")
	p.switch_to(7)
	p.select_ammo(C.STONE)
	p.switch_to(C.GUIDED)
	check(p.kind==C.STONE and !C.accepts(C.GUIDED,C.TRANSFER),"guided stone")
	p.switch_to(8)
	check(p.kind==1,"stone never enters a gun")
	fire(C.STONE)
	tick(3)
	check(enemy.hp==0,"one shot")
	enemy.hp=100
	fire(C.BOUNCE)
	tick(2)
	check(enemy.hp==82 and sim.balls[sim.serial][1].z>0,"player bounce")
	sim.balls.clear()
	p.position.x=2.
	fire(C.BOUNCE)
	tick(3)
	check(sim.balls[sim.serial][1].z>0,"wall bounce")
	sim.balls.clear()
	fire(C.TRANSFER)
	tick(3)
	check(p.position.z< -6 and p.position.z> -6.8 and p.warp==1,"wall transfer on near side")
	p.position=Vector3.UP*.04
	fire(C.TRANSFER)
	tick(3)
	check(p.position.z==-4. and enemy.position.z==0. and enemy.warp==1,"swap")
	p.position=Vector3.UP*.04
	enemy.position=Vector3(0,.04,-1.7)
	enemy.hp=100
	p.switch_to(C.ICICLE)
	p.cool=0.
	check(sim.launch(p) and enemy.hp==65 and !sim.launch(p) and sim.balls.is_empty(),"melee hit and cooldown")
	enemy.position.z=-4.
	p.cool=0.
	check(sim.launch(p) and enemy.hp==65,"melee range")
	enemy.hp=100
	enemy.position.x=5.1
	sim.blast(space,players,Vector3(0,.1,-4),1,0,5.,50)
	check(enemy.hp==100,"outside five metres")
	enemy.position.x=0.
	fire(C.GRENADE)
	tick(15)
	check(enemy.hp==50 and p.hp==100,"grenade fixed damage")
	fire(C.GRENADE)
	tick(15)
	check(enemy.hp==0,"second grenade")
	p.pitch=-.65
	fire(C.SMOKE)
	tick(15)
	check(sim.clouds.size()==1,"smoke detonates on floor")
	var center=sim.clouds.values()[0][0]
	check(sim.obscured(center+Vector3.RIGHT*4.9,center+Vector3.RIGHT*6.) and !sim.obscured(center+Vector3.RIGHT*5.1,center+Vector3.RIGHT*6.),"smoke radius")
	impacts.clear()
	fire(C.FRAG)
	tick(60)
	check(impacts.size()==9 and sim.balls.is_empty(),"eight secondary impacts")
	for event in impacts.slice(1):
		check(event[1]==C.SHARD and event[0].distance_to(impacts[0][0])<=2.,"fragment radius")
	print("Arsenal failures: ",failures)
	quit(failures)
