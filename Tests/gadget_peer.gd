extends SceneTree
# Launch two editor instances with -- --volatile --port N, adding --host --map 0
# to the headless host only. The graphical guest presses the real response key.
func _initialize():run.call_deferred()

func run():
	var args=OS.get_cmdline_user_args()
	if !args.has("--volatile"):
		quit(2)
		return
	var g=preload("res://main.tscn").instantiate()
	root.add_child(g)
	var host=args.has("--host")
	if !host:
		g.net.career.toggle_weapon(9)
		g.connect_server("127.0.0.1",int(g.option("--port","28998")))
	var sent=false
	var shot=0
	for i in 550:
		await physics_frame
		if g.players.size()!=2:continue
		if host:
			var p=g.players[1]
			var guest=g.players.values().filter(func(other):return other.uid!=1)[0]
			if !shot:
				if guest.ack<6 or guest.owned!=[7,9,13]:continue
				guest.spawn(Vector3(-8,.04,0),0.)
				guest.effects.times.clear()
				p.configure([[9],[4]])
				p.spawn(Vector3(7,.04,0),PI/2)
				p.slot=9
				p.kind=4
				g.local_cmd[5]=9
				g.snow.launch(p)
				shot=g.snow.serial
			elif g.snow.balls.has(shot) and g.snow.balls[shot][1].y>6.:
				print("PASS server deflected after client input")
				await create_timer(.3).timeout
				quit()
				return
		else:
			var p=g.players[g.net.local]
			var alert=g.snow.warning(p)
			if !sent and alert and alert.kind==4:
				var e=InputEventKey.new()
				e.pressed=true
				e.physical_keycode=g.ui.free_key(alert.key)
				e.keycode=e.physical_keycode
				g.ui._input(e)
				sent=true
			elif sent and !alert and p.hp==100 and p.owned==[7,9,13]:
				print("PASS guest saw warning and cleared lock")
				quit()
				return
	print("FAIL homing network timeout ",sent,shot)
	quit(1)
