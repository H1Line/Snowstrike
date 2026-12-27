extends SceneTree

const Body=preload("res://Player/player.tscn")
const Snow=preload("res://Snowballs/simulation.gd")
const C=preload("res://Inventory/catalog.gd")
var players={}
var sim=Snow.new()
var failures=0

func check(result,title):
	print("PASS " if result else "FAIL ",title)
	if !result:failures+=1

func _initialize():run.call_deferred()

func solid(size,point):
	var body=StaticBody3D.new()
	var shape=CollisionShape3D.new()
	shape.shape=BoxShape3D.new()
	shape.shape.size=size
	body.add_child(shape)
	body.position=point
	root.add_child(body)

func step(count):
	for i in count:sim.step(1./60,root.world_3d.direct_space_state,players)

func setup(p,id):
	p.configure([[id],[4]])
	p.spawn(Vector3.ZERO,0.)
	p.slot=id
	p.kind=4
	p.effects.times.clear()

func run():
	solid(Vector3(60,1,60),Vector3(0,-.5,0))
	solid(Vector3(10,8,1),Vector3(0,4,-10))
	for id in [1,2]:
		var p=Body.instantiate()
		p.uid=id
		p.team=id-1
		root.add_child(p)
		players[id]=p
	sim.hit.connect(func(p,hp,_owner,_headshot):p.hp=maxi(0,p.hp-hp))
	var a=players[1]
	var b=players[2]
	setup(a,C.ROCKET)
	b.spawn(Vector3(0,0,-8),0.)
	b.effects.times.clear()
	await physics_frame
	var ammo=a.bag[4]
	a.throw_tick(16,sim)
	step(20)
	check(b.hp==0 and a.bag[4]==ammo and a.charges==2,"rocket direct hit, dedicated ammunition")
	a.cool=0.
	a.pitch=-1.52
	a.throw_tick(16,sim)
	check(a.charges==2,"no repeated rocket on held trigger")
	a.throw_tick(0,sim)
	a.throw_tick(16,sim)
	step(4)
	check(a.velocity.y>=14. and a.hp==100,"rocket jump")
	a.configure([[C.GUIDED,C.ROCKET],[]])
	a.spawn(Vector3.ZERO,0.)
	a.switch_to(C.GUIDED)
	check(a.owned==[7,9,13,10] and a.available()==6,"guided secondary and separate gadget")
	for magazine in 2:
		for j in 6:
			a.cool=0.
			check(sim.launch(a),"guided magazine %d round %d"%[magazine,j])
			sim.balls.clear()
		check(a.available()==0 and a.charges==3,"guided leaves rocket charges intact")
		for k in 60:a.equip([0,Vector2.ZERO,0.,0.,0,C.GUIDED,0])
		check(a.available()==6,"full automatic guided reload")
	for id in [C.ROCKET]:
		setup(a,id)
		for j in C.LIMIT[id]:
			a.cool=0.
			a.kind=0
			check(sim.launch(a),"charge %d/%d"%[id,j])
			sim.balls.clear()
			a.spawn(Vector3.ZERO,0.)
			for k in 70:a.equip([0,Vector2.ZERO,0.,0.,32,id,8])
		a.cool=0.
		check(!sim.launch(a) and a.charges==0,"no recharge after respawn or R")
	for id in C.PODS:
		setup(a,id)
		a.pitch=.5
		sim.launch(a)
		check(a.charges==C.LIMIT[id],"no charge in flight")
		step(90)
		check(sim.field.units.is_empty() and a.charges==C.LIMIT[id],"wall preserves charge")
	setup(a,C.TURRET)
	a.cool=0.
	a.pitch=-.35
	a.throw_tick(a.TAP,sim)
	step(45)
	check(sim.field.units.size()==1 and a.charges==1,"ground deploys turret and costs one charge")
	if sim.field.units.is_empty():
		quit(1)
		return
	var unit=sim.field.units.values()[0]
	a.spawn(Vector3.RIGHT*4,0.)
	a.pitch=-.35
	sim.launch(a)
	step(45)
	check(sim.field.units.size()==1 and a.charges==1,"respawn keeps active turret limit and spare charge")
	b.spawn(unit.body.position+Vector3.RIGHT*6,PI/2)
	b.effects.times.clear()
	await physics_frame
	step(55)
	check(b.hp<100 and a.hp==100,"automatic fire against enemy")
	b.configure([[C.ROCKET],[]])
	b.spawn(unit.body.position+Vector3.RIGHT*6,PI/2)
	b.slot=C.ROCKET
	b.pitch=-.17
	sim.launch(b)
	step(15)
	check(sim.field.units.is_empty(),"enemy can destroy turret")
	for i in 4:
		var owner=Body.instantiate()
		owner.uid=10+i
		owner.team=0
		root.add_child(owner)
		players[owner.uid]=owner
		setup(owner,C.TURRET)
		owner.position=Vector3(i*3,0,12)
		owner.pitch=-.35
		sim.launch(owner)
	step(45)
	check(sim.field.units.size()==3,"team turret limit")
	step(900)
	check(sim.field.units.is_empty(),"turrets expire")
	sim.field.clear()
	a.position=Vector3.ZERO
	setup(a,C.FORT)
	a.pitch=-.35
	sim.launch(a)
	step(45)
	check(sim.field.units.size()==1 and a.charges==2,"igloo placement costs one charge")
	if !sim.field.units.is_empty():
		a.cool=0.
		sim.launch(a)
		step(45)
		check(a.charges==2 and sim.field.units.size()==1,"overlap preserves charge")
		var state=sim.field.pack()
		sim.field.clear()
		sim.field.read(root,state)
		unit=sim.field.units.values()[0]
		a.position=unit.body.position
		a.hp=30
		b.hp=50
		await physics_frame
		var wall=root.world_3d.direct_space_state.intersect_ray(PhysicsRayQueryParameters3D.create(a.eye(),a.eye()+Vector3.RIGHT*5,1))
		check(wall and wall.collider==unit.body,"replicated cover blocks shots")
		step(62)
		check(a.hp==40 and b.hp==50,"fort heals allies")
		step(900)
		check(sim.field.units.is_empty(),"fort expires")
	quit(failures)
