extends SceneTree
func _initialize():
	run.call_deferred()
func run():
	var g=preload("res://MatchManager/match.gd").new()
	root.add_child(g)
	var blocker=ENetMultiplayerPeer.new()
	if blocker.create_server(0,1)!=OK:
		quit(1)
		return
	var busy=blocker.host.get_local_port()
	g.host(busy,true,false,true)
	var ok=g.phase=="lobby" and g.net.online and g.net.port!=busy and g.msg!=""
	print("PASS occupied port fallback" if ok else "FAIL occupied port fallback")
	g.leave()
	blocker.close()
	quit(0 if ok else 1)
