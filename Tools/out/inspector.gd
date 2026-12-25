@tool
extends SceneTree
func _initialize():
	run.call_deferred()
func run():
	for i in 16:await process_frame
	var map=load("res://Level/TechnicalTest.tscn").instantiate()
	root.add_child(map)
	print("EDITOR ",Engine.is_editor_hint()," CHECK ",map.validate())
	map.free()
	for i in 10:await process_frame
	quit()
