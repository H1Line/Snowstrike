extends SceneTree
func _initialize():run.call_deferred()
func run():
	var g=preload("res://MatchManager/match.gd").new()
	g.assault_map=preload("res://Level/TechnicalTest.tscn")
	root.add_child(g)
	g.set_physics_process(false)
	g.chosen_mode=3
	g.host(0,false)
	await physics_frame
	var panel=preload("res://Level/debug.gd").new()
	panel.game=g
	root.add_child(panel)
	for code in [KEY_F2,KEY_F3,KEY_F7,KEY_F8,KEY_B]:
		var e=InputEventKey.new()
		e.pressed=true
		e.keycode=code
		panel._input(e)
	await process_frame
	await process_frame
	var s=g.rules.assault
	var ok=panel.text.contains("COUNTER") and panel.visible and s.sector==1 and s.phase==s.Phase.COUNTER and panel.bounds.get_child_count()>0
	print("PASS " if ok else "FAIL ",panel.text)
	quit(0 if ok else 1)
