extends SceneTree
var g
var fails=0
func _initialize():run.call_deferred()
func check(ok,label):
	if !ok:fails+=1
	print("PASS " if ok else "FAIL ",label)
func shot(label):
	await process_frame
	await RenderingServer.frame_post_draw
	if OS.get_cmdline_user_args().has("--capture"):root.get_texture().get_image().save_png("res://Tools/out/"+label+".png")
func run():
	if !OS.get_cmdline_user_args().has("--volatile"):
		quit(2)
		return
	g=preload("res://main.tscn").instantiate()
	root.add_child(g)
	var profile=g.net.career
	var reel=g.ui.front.reel
	profile.case_rng.seed=98
	profile.cases=3
	profile.fahrenheit=180
	g.ui.show_page("gear")
	g.ui.choose("gun/8")
	await shot("polar_shop")
	g.ui.choose("use_gun")
	g.ui.choose("use_gun")
	check(profile.guns==[8],"buy and equip Polar")
	g.ui.show_page("craft")
	g.ui.choose("open_case")
	g.ui.choose("open_case")
	check(reel.active and profile.cases==2,"no double spend")
	await create_timer(2.2).timeout
	await shot("case_spin")
	await create_timer(3.).timeout
	await shot("case_result")
	check(reel.position()==reel.WIN and g.ui.rows.has("close"),"natural finish")
	g.ui.choose("again_case")
	g.ui.back()
	check(profile.cases==1 and reel.active,"escape skips")
	g.ui.back()
	check(!reel.active,"escape exits result")
	g.ui.choose("open_case")
	g.ui.choose("skip")
	await shot("case_last")
	check(profile.cases==0 and !g.ui.rows.has("again_case"),"last case")
	g.ui.choose("close")
	g.host(0,false)
	var p=g.players[1]
	g.local_cmd[5]=8
	await create_timer(.48).timeout
	await shot("polar_hip")
	check(p.slot==8 and p.stock[8]==4,"equipped rifle in play")
	g.leave()
	g.queue_free()
	await process_frame
	quit(fails)
