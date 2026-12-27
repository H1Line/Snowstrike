extends SceneTree
# Run headless against a fresh local dedicated server with -- --volatile --port N.
func _initialize():run.call_deferred()

func run():
	if DisplayServer.get_name()!="headless" or !OS.get_cmdline_user_args().has("--volatile"):
		quit(2)
		return
	var g=preload("res://main.tscn").instantiate()
	root.add_child(g)
	var profile=g.net.career
	profile.finish(15,true)
	profile.fahrenheit+=180
	profile.buy(8)
	profile.toggle_weapon(8)
	profile.toggle_weapon(9)
	profile.craft(1)
	profile.toggle_snow(1)
	g.connect_server("127.0.0.1",int(g.option("--port","28998")))
	for i in 600:
		await physics_frame
		if g.can_start():break
	if !g.can_start():
		print("FAIL no host in warmup")
		quit(1)
		return
	var p=g.players[g.net.local]
	if p.owned!=[7,8,9,13] or p.bag[1]!=16 or p.kinds!=[1]:
		print("FAIL kit in lobby")
		quit(1)
		return
	var seq=g.seq+1
	g.local_cmd[3]=.55
	g.local_cmd[4]=16|p.TAP
	await physics_frame
	g.local_cmd[4]=0
	if p.shots!=1 or !g.snow.balls.has(-seq):
		print("FAIL immediate prediction")
		quit(1)
		return
	for i in 120:
		await physics_frame
		if p.ack>=seq:break
	if p.ack<seq or p.shots!=1 or !g.snow.balls.has(-seq) or g.snow.balls[-seq].size()!=5 or !g.predicted.balls.is_empty():
		print("FAIL single acknowledged throw")
		quit(1)
		return
	print("PASS immediate throw and authoritative handoff")
	g.local_cmd[5]=8
	g.local_cmd[6]=3
	g.local_cmd[4]=16
	for i in 180:
		await physics_frame
		if p.bag[1]<16:break
	g.local_cmd[4]=0
	if p.bag[1]>=16 or p.slot!=8:
		print("FAIL remote launcher fire")
		quit(1)
		return
	print("PASS received loadout and fired special snow in warmup")
	g.request_start()
	for i in 180:
		await physics_frame
		if g.phase=="play":break
	var ok=g.phase=="play" and p.bag[1]==16 and p.owned==[7,8,9,13] and profile.cases==1
	print("PASS match kit restored" if ok else "FAIL remote match reset")
	g.leave()
	g.queue_free()
	await process_frame
	quit(0 if ok else 1)
