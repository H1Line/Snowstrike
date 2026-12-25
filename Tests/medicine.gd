extends SceneTree
var fails=0
func _initialize():run.call_deferred()

func check(ok,label):
	if !ok:fails+=1
	print("PASS " if ok else "FAIL ",label)

func run():
	if !OS.get_cmdline_user_args().has("--volatile"):
		quit(2)
		return
	var game=preload("res://main.tscn").instantiate()
	root.add_child(game)
	game.host(0,false)
	game.rules.prep=0
	game.set_physics_process(false)
	var p=game.players[1]
	var press=InputEventKey.new()
	press.physical_keycode=KEY_C
	press.keycode=KEY_C
	press.pressed=true
	game.ui._input(press)
	var cmd=game.capture(p)
	check(cmd[4]&p.HEAL and !(game.capture(p)[4]&p.HEAL),"C triggers once")
	p.equip(cmd)
	check(p.heals==10 and p.heal_ticks==0,"no use at full HP")
	p.hp=37
	p.equip(cmd)
	check(p.hp==59 and p.heals==9 and p.heal_ticks==300,"first heal")
	for i in 299:p.equip(cmd)
	check(p.hp==59 and p.heals==9 and p.heal_ticks==1,"locked for 299 more ticks")
	p.equip(cmd)
	check(p.hp==81 and p.heals==8,"ready on 300th tick")
	for use in 8:
		p.hp=70
		for i in 300:p.equip(cmd)
	p.hp=70
	for i in 301:p.equip(cmd)
	check(p.heals==0 and p.hp==70,"10 charges and no passive refill")
	p.hp=0
	p.wait=.01
	game.simulate(p)
	check(p.hp==100 and p.heals==10 and p.heal_ticks==0,"new life")
	game.joined(3,"peer",1,[[8],[2,4]])
	var peer=game.players[3]
	peer.hp=97
	cmd[0]=peer.ack+1
	cmd[5]=8
	cmd[6]=4
	game.accept(3,[cmd,cmd])
	game.simulate(peer)
	check(peer.kind==0 and peer.kinds==[4] and peer.hp==100 and peer.heals==9,"remote command and old loadout")
	game.simulate(peer)
	check(!(peer.cmd[4]&peer.HEAL),"no replay on missing input")
	p.receive(bytes_to_var(var_to_bytes(peer.pack())))
	check(p.heals==9 and p.heal_ticks==299 and p.hp==100,"snapshot roundtrip")
	game.leave()
	game.queue_free()
	await process_frame
	quit(fails)
