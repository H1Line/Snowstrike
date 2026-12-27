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
	check(p.hp==37 and p.heals==9 and p.heal_ticks==300,"first heal starts without instant HP")
	for i in 60:p.equip(cmd)
	check(p.hp==44,"first second restores 7")
	for i in 60:p.equip(cmd)
	check(p.hp==65,"second second restores 21")
	for i in 59:p.equip(cmd)
	check(p.hp<100,"not full before 3 seconds")
	p.equip(cmd)
	check(p.hp==100 and p.recovery_left==0,"third second restores 35")
	p.hp=50
	for i in 119:p.equip(cmd)
	check(p.hp==50 and p.heals==9 and p.heal_ticks==1,"cooldown retained")
	p.equip(cmd)
	check(p.recovery_left==180 and p.heals==8,"ready on 300th tick")
	for i in 60:p.equip(cmd)
	p.hp-=25
	check(p.hp==30 and !p.begin_recovery(),"damage applies and healing does not stack")
	for i in 120:p.equip(cmd)
	check(p.hp==100,"remaining recovery adapts to damage")
	for use in 8:
		p.hp=70
		for i in 300:p.equip(cmd)
	for i in 180:p.equip(cmd)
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
	check(peer.kind==0 and peer.kinds==[4] and peer.hp==97 and peer.heals==9 and peer.recovery_left==180,"remote command and old loadout")
	game.simulate(peer)
	check(!(peer.cmd[4]&peer.HEAL),"no replay on missing input")
	p.receive(bytes_to_var(var_to_bytes(peer.pack())))
	check(p.heals==9 and p.heal_ticks==299 and p.hp==97 and p.recovery_left==179 and is_equal_approx(p.recovery_fraction,peer.recovery_fraction),"snapshot roundtrip")
	peer.effects.times.clear()
	game.damage(peer,100,1)
	check(peer.hp==0 and peer.recovery_left==0,"elimination cancels treatment")
	game.leave()
	if game.audio:game.audio.queue_free()
	await create_timer(.2).timeout
	game.queue_free()
	await process_frame
	quit(fails)
