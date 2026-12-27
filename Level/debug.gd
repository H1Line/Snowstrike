extends Label
var game
var bounds
var selected=0
var expanded=false
func _ready():
	position=Vector2(12,115)
	tab_stops=PackedFloat32Array([139,278])
	add_theme_font_override("font",preload("res://Assets/fonts/Inter.ttf"))
	add_theme_font_size_override("font_size",14)
	var bg=StyleBoxFlat.new()
	bg.bg_color=Color("181818ed")
	bg.set_content_margin_all(12)
	add_theme_stylebox_override("normal",bg)
func _process(_dt):
	visible=expanded and game.phase=="play" and game.rules.mode==3 and game.net.server
	if !visible:return
	var s=game.rules.assault
	selected%=s.progress.size()
	text="Сектор %d [%s]\nКоманды %s\n\n"%[s.sector,s.Phase.keys()[s.phase],s.counts]
	text+="[F3] Сектор\t[F4] Цель %d\t[F5] Захват\n"%(selected+1)
	text+="[F6] Сброс\t[F7] Горн\t[F8] Перелом\n"
	text+="[F9] Успех\t[F10] Провал\t[Home] Заново\n"
	text+="[B] Границы\tРезерв [ и ]"
func _input(e):
	if !(e is InputEventKey and e.pressed and !e.echo) or !game.net.server or game.rules.mode!=3 or game.phase!="play":return
	if e.keycode==KEY_F2:
		expanded=!expanded
		if is_instance_valid(bounds):bounds.visible=expanded
		return
	if !expanded:return
	var r=game.rules
	var s=r.assault
	match e.keycode:
		KEY_F3:
			s.phase=s.Phase.NORMAL
			r.prep=0
			s.previous=-1
			s.evacuating=-1
			s.remaining=0.
			s.open_sector((s.sector+1)%s.sectors.size())
			for player in game.players.values():
				if player.hp>0:game.spawn(player)
		KEY_F4:selected=(selected+1)%s.progress.size()
		KEY_F5:s.claim(r,selected%s.progress.size())
		KEY_F6:s.clear_progress()
		KEY_F7:s.horn_sound.emit()
		KEY_F8:s.start_counter()
		KEY_F9:s.resolve(r,true)
		KEY_F10:s.resolve(r,false)
		KEY_BRACKETLEFT:s.lives=maxi(0,s.lives-1)
		KEY_BRACKETRIGHT:s.lives+=1
		KEY_HOME:game.start()
		KEY_B:
			if is_instance_valid(bounds):
				bounds.free()
				return
			bounds=Node3D.new()
			s.level.add_child(bounds)
			for area in s.level.area_index:
				for c in area.get_children():
					if c is CollisionShape3D and c.shape:
						var mesh=MeshInstance3D.new()
						mesh.mesh=c.shape.get_debug_mesh()
						bounds.add_child(mesh)
						mesh.global_transform=c.global_transform
		_:return
	game.important=true
