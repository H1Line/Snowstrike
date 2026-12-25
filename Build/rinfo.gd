extends SceneTree
func _initialize():run.call_deferred()
func run():
	var rig=load("res://Assets/models/winter.glb").instantiate()
	root.add_child(rig)
	rig.print_tree_pretty()
	var a=rig.find_child("AnimationPlayer",true,false)
	print(a.get_animation_list())
	var s=rig.find_children("*","Skeleton3D",true,false)[0]
	for i in s.get_bone_count():
		if i<10:print(i, s.get_bone_name(i), s.get_bone_global_pose(i).origin)
	for name in ["Idle","CrouchIdle","CrouchWalk","Slide","Jump_InPlace"]:
		if a.has_animation(name):
			a.play(name)
			a.seek(.33,true)
			for b in ["Hips","Thigh.R","Shin.R","Foot.R","Head"]:print(b,s.get_bone_global_pose(s.find_bone(b)).origin)
			print(name, " ",a.get_animation(name).length," ",s.get_bone_global_pose(s.find_bone("Hips")).origin)
	quit()
