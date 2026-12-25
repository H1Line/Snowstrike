extends SceneTree
func _initialize():run.call_deferred()
func run():
	var g=load("res://main.tscn").instantiate()
	root.add_child(g)
	g.chosen_mode=3
	g.host(0,false)
	var s=g.rules.assault
	g.rules.prep=0
	s.phase=s.Phase.NORMAL
	var p=g.players[1]
	var at=Vector3(-132,3.46,20)
	p.spawn(at,0)
	g.local_cmd[2]=-2.38
	g.local_cmd[3]=-.08
	await create_timer(.48).timeout
	await RenderingServer.frame_post_draw
	root.get_texture().get_image().save_png(ProjectSettings.globalize_path("res://Build/Previews/location.png"))
	s.claim(g.rules,0)
	await create_timer(.18).timeout
	print("AFTER FIRST ",s.sector," ",s.progress)
	s.claim(g.rules,1)
	await create_timer(.08).timeout
	s.remaining=.06
	await create_timer(.32).timeout
	await RenderingServer.frame_post_draw
	root.get_texture().get_image().save_png(ProjectSettings.globalize_path("res://Build/Previews/exit.png"))
	print("EXIT ",s.sector," ",s.evacuating," ",p.hp," ",p.position)
	s.previous=-1
	s.evacuating=-1
	s.open_sector(2)
	p.spawn(Vector3(16,3,69),0)
	g.local_cmd[2]=-1.32
	await create_timer(.5).timeout
	await RenderingServer.frame_post_draw
	root.get_texture().get_image().save_png(ProjectSettings.globalize_path("res://Build/Previews/rope.png"))
	quit()
