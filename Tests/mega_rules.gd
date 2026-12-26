extends SceneTree

func _initialize():
	var r=preload("res://GameModes/rules.gd").new()
	r.reset(r.MEGA)
	var p={"team":0,"hp":100,"uid":1,"deaths":0,"position":Vector3.ZERO}
	var players={1:p,2:{"team":1,"hp":100,"position":Vector3.ONE}}
	r.step(901.,players)
	assert(r.winner==-1 and r.scores==[1,1])
	for death in range(1,5):
		p.hp=0
		p.deaths=death
		p.wait=3.
		r.eliminated(p)
		r.step(.1,players)
		assert((p.wait>0)==(death<=3))
		assert(r.winner==(-1 if death<=3 else 1))
	r.reset(r.MEGA)
	p.hp=100
	r.step(.1,players)
	players.erase(2)
	r.step(.1,players)
	assert(r.winner==0)
	print("PASS mega lives and disconnect")
	var feed=preload("res://UI/match_events.gd").new()
	for i in 7:feed.post(str(i),Color.WHITE)
	feed.post("6",Color.WHITE)
	assert(feed.items.size()==4 and feed.items[0].count==2)
	feed.post("storm",Color.WHITE,true)
	feed.tick(.25)
	assert(feed.items.size()==5)
	feed.tick(3.)
	assert(feed.items.is_empty())
	quit()
