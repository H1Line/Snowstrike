extends SceneTree
func _initialize():run.call_deferred()
func run():
	var args=OS.get_cmdline_user_args()
	var g=preload("res://main.tscn").instantiate()
	root.add_child(g)
	var host=args.has("--host")
	if !host:
		g.net.career.toggle_gadget(11)
		g.connect_server("127.0.0.1",int(g.option("--port","28998")))
	var sent=false
	for i in 700:
		await physics_frame
		if g.players.size()!=2:continue
		if host:
			var p=g.players.values().filter(func(player):return player.uid!=1)[0]
			if !sent and p.ack>6 and p.owned==[7,11]:
				p.spawn(Vector3(-8,.04,0),-PI/2)
				p.pitch=-1.05
				p.slot=11
				p.throw_tick(256,g.snow)
				sent=true
			if sent and g.snow.field.units.size()==1:
				print("PASS host built turret")
				await create_timer(.7).timeout
				quit()
				return
		else:
			var p=g.players[g.net.local]
			if p.charges==1 and p.owned==[7,11] and g.snow.field.units.size()==1:
				print("PASS guest sees turret and remaining charge")
				quit()
				return
	print("FAIL ",host)
	quit(1)
