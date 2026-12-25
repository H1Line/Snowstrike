extends SceneTree
# The accelerated ending exists only in this test, outside the shipping mode.
func _initialize():run.call_deferred()
func run():
	var game=preload("res://main.tscn").instantiate()
	# Drive both peers toward the prototype's opening objectives.
	game.assault_map=null
	root.add_child(game)
	if !game.net.server:return
	while game.serial<1:await physics_frame
	for i in 420:await physics_frame
	if game.serial==1 and game.phase=="play":game.rules.assault.finish(game.rules,0)
