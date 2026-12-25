extends SceneTree
func _initialize():run.call_deferred()
func run():
	var g=preload("res://main.tscn").instantiate()
	root.add_child(g)
	var host=g.net.server
	var watched=0
	var switched=0
	var start=Time.get_ticks_msec()
	var death=0
	while Time.get_ticks_msec()-start<21000:
		await process_frame
		if host:
			if g.phase=="lobby" and g.players.size()>1:g.start()
			if g.phase=="play" and g.rules.prep==0. and death==0:
				for p in g.players.values():
					if p.uid>1:
						g.damage(p,150,1)
						death=Time.get_ticks_msec()
			if death!=0 and Time.get_ticks_msec()-death>4500:
				print("PASS host")
				g.shutdown()
				return
		elif g.phase=="play":
			var p=g.players[g.net.local]
			if p.hp<=0 and g.view.watching!=0:
				var target=g.players[g.view.watching]
				if p.team!=target.team or target.hp<=0:
					print("FAIL invalid target")
					quit(1)
					return
				if watched==0:
					watched=target.uid
					var e=InputEventMouseButton.new()
					e.button_index=1
					e.pressed=true
					g.ui._input(e)
				elif target.uid!=watched:switched=target.uid
			if p.hp>0 and switched!=0 and g.view.focus==p.uid and g.view.watching==0:
				print("PASS online watch ",watched," switch ",switched," and return")
				g.shutdown()
				return
	print("FAIL timeout")
	quit(1)
