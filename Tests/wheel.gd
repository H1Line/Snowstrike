extends SceneTree
const Menu=preload("res://UI/career_menu.gd")
var fails=0
func _initialize():run.call_deferred()

func check(ok,label):
	if !ok:fails+=1
	print("PASS " if ok else "FAIL ",label)

func snap(label):
	await process_frame
	await RenderingServer.frame_post_draw
	root.get_texture().get_image().save_png(ProjectSettings.globalize_path("res://Tools/out/"+label+".png"))

func run():
	if !OS.get_cmdline_user_args().has("--volatile"):
		quit(2)
		return
	var g=preload("res://main.tscn").instantiate()
	root.add_child(g)
	var profile=g.net.career
	var path="user://wheel_test_%d.cfg"%OS.get_process_id()
	profile.open(path)
	profile.crafted=[1,2,3,4,5]
	profile.kinds=[1,4,2,5,3]
	profile.move_snow(4,-1)
	var restored=profile.get_script().new()
	restored.open(path)
	check(restored.kinds==[4,1,5,3] and 2 not in restored.crafted,"order persists")
	DirAccess.remove_absolute(path)
	profile.path=""
	profile.kinds=restored.kinds
	g.ui.show_page("loadout")
	g.ui.choose("slot/1")
	g.ui.front.kind=4
	for i in 12:await process_frame
	await snap("wheel_editor")
	g.host(0,false)
	g.set_physics_process(false)
	g.ui.set_process_input(false)
	var p=g.players[1]
	g.ui.radial=true
	g.ui.reload_time=1.
	for n in range(1,6):
		p.kinds=profile.kinds.slice(0,n-1)
		var counts={}
		for i in 360:
			var k=Menu.wheel_pick(p.kinds,Vector2.from_angle(deg_to_rad(i+.5))*100)
			counts[k]=counts.get(k,0)+1
		var ok=counts.size()==n
		for k in [0]+p.kinds:ok=ok and counts.get(k,0)==360/n
		check(ok,"equal sectors "+str(n))
		g.ui.cursor=Vector2.from_angle(Menu.wheel_start(n)+TAU/n)*120
		g.ui.choice=Menu.wheel_pick(p.kinds,g.ui.cursor)
		check(g.ui.choice==(0 if n==1 else 4),"position maps to item "+str(n))
		await snap("wheel_"+str(n))
	p.bag[4]=0
	var motion=InputEventMouseMotion.new()
	motion.relative=Vector2.ZERO
	g.ui._input(motion)
	check(g.ui.choice==-1,"exhausted item stays in place and cannot be selected")
	g.leave()
	g.queue_free()
	await create_timer(.2).timeout
	quit(fails)
