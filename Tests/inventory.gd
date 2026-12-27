extends SceneTree
const Career=preload("res://Inventory/career.gd")
var fails=0
func check(ok,label):
	if !ok:fails+=1
	print("PASS " if ok else "FAIL ",label)
func _initialize():run.call_deferred()
func run():
	var filename="user://career_test_%d.cfg"%OS.get_process_id()
	var profile=Career.new()
	profile.open(filename)
	check(profile.recipes==[1] and !profile.buy(1) and !profile.craft(1),"fresh profile")
	profile.finish(15,true)
	check(profile.cases==1 and profile.ice==5 and profile.fahrenheit==45 and profile.recipes==[1,3],"daily rewards")
	var sample=Career.new()
	sample.cases=1
	var prize=sample.open_case()
	check(!prize.is_empty() and sample.open_case().is_empty(),"one reward per case")
	var counts={"weapon":0,"recipe":0,"ice":0,"fahrenheit":0}
	var rng=RandomNumberGenerator.new()
	rng.seed=1234
	var pool=profile.case_pool()
	for i in 20000:
		var drop=Career.draw_prize(pool,rng)
		counts[drop[0]]+=1
	print("POOL ",counts)
	check(counts.weapon>400 and counts.weapon<800 and counts.recipe>1150 and counts.recipe<1650 and counts.fahrenheit>4600 and counts.fahrenheit<5400 and counts.ice>12500,"reward odds")
	profile.cases=0
	profile.ice+=3
	check(profile.buy(0) and !profile.buy(0) and profile.toggle_weapon(0),"permanent purchase")
	check(profile.craft(1) and !profile.craft(1) and !profile.craft(4) and profile.toggle_snow(1),"recipe and craft")
	profile.finish(0,false)
	check(profile.fahrenheit==15,"no duplicate reward")
	var loaded=Career.new()
	loaded.open(filename)
	check(loaded.kit()==[[0],[1]] and loaded.ice==5 and loaded.cases==1 and loaded.fahrenheit==15,"load profile")
	var host=Career.new()
	host.open(filename)
	check(!host.grant("cases",-2) and !host.grant("cases",0) and !host.grant("day",3) and !host.grant("ice",1000000),"only supported positive grants")
	check(host.grant("fahrenheit",100) and host.grant("ice",15) and host.grant("cases",4),"grant resources")
	check(host.unlock_all() and host.unlock_all(),"repeat unlock")
	var restored=Career.new()
	restored.open(filename)
	check(restored.fahrenheit==115 and restored.ice==20 and restored.cases==5,"admin balances persist")
	check(restored.weapons==Career.PRICE.keys() and restored.crafted==Career.SPECIAL and restored.recipes==Career.SPECIAL,"full catalogue persists")
	check(restored.progress==loaded.progress and restored.kit()==[[0],[1]],"preserve equipped kit and quests")
	check(restored.toggle_weapon(8) and restored.toggle_snow(5) and !restored.open_case().is_empty(),"new items and cases usable")
	var polar=Career.new()
	polar.open(filename)
	check(polar.guns==[8,0] and polar.case_pool().odds==[0,0,25,75],"rifle persists and no duplicate unlocks")
	polar.toggle_weapon(5)
	polar.toggle_weapon(2)
	polar.toggle_gadget()
	var saved=Career.new()
	saved.open(filename)
	check(saved.kit()[0]==[5,2,10] and 8 in saved.weapons and 0 in saved.weapons,"replace within classes and persist gadget")
	for i in 5:loaded.finish(15,true)
	check(loaded.fahrenheit==195 and 4 in loaded.recipes and 5 in loaded.recipes,"weekly rewards")
	loaded.refresh(20003)
	loaded.progress=[1,1,1,1,1,1]
	loaded.refresh(20004)
	check(loaded.progress==[0,0,0,1,1,1],"daily rollover")
	loaded.refresh(20010)
	check(loaded.progress==[0,0,0,0,0,0] and 4 in loaded.recipes and 0 in loaded.weapons,"weekly rollover")
	DirAccess.remove_absolute(filename)
	var g=preload("res://MatchManager/match.gd").new()
	root.add_child(g)
	g.net.career=profile
	profile.path=""
	g.host(0,false)
	var a=g.players[1]
	check(a.owned==[7,0,13] and a.bag[1]==Career.SUPPLY[1],"selected items")
	for i in 100:
		a.cool=0.
		g.snow.launch(a)
	check(a.shots==100 and is_inf(a.available()),"unlimited basic")
	a.equip([1,Vector2.ZERO,0.,0.,0,7,3])
	a.cool=0.
	g.snow.launch(a)
	g.spawn(a)
	check(a.owned==[7,0,13] and a.bag[1]==Career.SUPPLY[1]-1,"survive respawn without refill")
	g.respawn_all()
	check(a.bag[1]==Career.SUPPLY[1]-1,"no refill between rounds")
	g.start()
	check(a.bag[1]==Career.SUPPLY[1],"next match replenishes")
	a.slot=0
	a.stock[0]=0
	for i in 120:a.equip([i,Vector2.ZERO,0.,0.,0,0,0])
	check(a.available()==20 and a.refill==0,"magazine auto reload")
	a.kind=1
	a.bag[1]=0
	for i in 120:a.equip([i,Vector2.ZERO,0.,0.,0,0,0])
	check(a.kind==0 and a.available()==20,"gun falls back to basic")
	g.joined(3,"peer",1,[[1,1,2,3,7,-4],[0,2,4,8]])
	var b=g.players[3]
	check(b.owned==[7,1,2,13] and 2 not in b.kinds and b.bag[2]==0 and b.bag[4]==Career.SUPPLY[4],"bounded remote kit")
	g.joined(4,"polar",0,[[7,8,7,5],[]])
	check(g.players[4].owned==[7,8,13] and g.players[4].stock[8]==4,"keep only the first primary weapon")
	quit(fails)
