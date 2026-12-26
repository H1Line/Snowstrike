extends RefCounted
const save_path="user://winter.cfg"
const labels=["Вперёд","Назад","Влево","Вправо","Прыжок","Спринт","Подкат","Рывок","Зарядить, выбор боеприпаса","Помощь, стойка зиплайна","Действие, трос","Таблица","Бросить или атаковать","Лечение"]
var keys=[KEY_W,KEY_S,KEY_A,KEY_D,KEY_SPACE,KEY_SHIFT,KEY_CTRL,KEY_ALT,KEY_R,KEY_E,KEY_F,KEY_TAB,0,KEY_C]
var altgr_ctrl=false
var cloud
var values={"fx":true,"bob":true,"fov":77.0,"sensitivity":2.4,"volume":70,"screen":true,"nick":"Иней","ip":"127.0.0.1","port":"28998","team":-1,"mode":3}
func read():
	var f=ConfigFile.new()
	if OS.get_cmdline_user_args().has("--volatile"):return
	if f.load(save_path)==OK:
		for field in values:values[field]=f.get_value("game",field,values[field])
		var k=f.get_value("game","keys",keys)
		if k.size()==14 and !f.has_section_key("game","heal_binding"):k.resize(13)
		if k.size()==13:
			var free=KEY_C
			for candidate in [KEY_C,KEY_V,KEY_H,KEY_X,KEY_B,KEY_J,KEY_G,KEY_N,KEY_K,KEY_Y,KEY_U,KEY_I,KEY_O,KEY_P]:
				if candidate not in k:
					free=candidate
					break
			k.append(free)
		if k.size()==keys.size():keys=k
		# Migrate the former default once. Keep custom bindings, including an explicit return to Q.
		if !f.has_section_key("game","alt_dash") and keys[7]==KEY_Q and !keys.has(KEY_ALT):keys[7]=KEY_ALT
func write():
	if cloud:
		cloud.changed_settings()
		return
	if OS.get_cmdline_user_args().has("--volatile"):return
	var f=ConfigFile.new()
	for field in values:f.set_value("game",field,values[field])
	f.set_value("game","keys",keys)
	f.set_value("game","alt_dash",true)
	f.set_value("game","heal_binding",true)
	f.save(save_path)

func apply_volume():
	AudioServer.set_bus_volume_db(0,linear_to_db(values.volume/100.0))

func apply(g):
	# A private lobby preference must not replace the live quick-match team.
	if g.phase=="menu":
		g.net.nick=values.nick.left(16)
		g.net.team=values.team
	apply_volume()
	var mode=DisplayServer.WINDOW_MODE_FULLSCREEN if values.screen else DisplayServer.WINDOW_MODE_WINDOWED
	if (DisplayServer.window_get_mode() in [DisplayServer.WINDOW_MODE_FULLSCREEN,DisplayServer.WINDOW_MODE_EXCLUSIVE_FULLSCREEN])!=values.screen:
		DisplayServer.window_set_mode(mode)

func held(i):
	return Input.is_mouse_button_pressed(MOUSE_BUTTON_LEFT) if keys[i]==0 else Input.is_physical_key_pressed(keys[i])
func key(i):
	return "ЛКМ" if keys[i]==0 else OS.get_keycode_string(keys[i])
func rebind(i,k):
	var old=keys.find(k)
	if old>=0:keys[old]=keys[i]
	keys[i]=k
	write()
func sample(c,stop):
	var was_ducking=bool(c[4]&4)
	c[1]=Vector2.ZERO
	c[4]=0
	if stop:
		altgr_ctrl=false
		return
	if held(10) and c[6]==0:c[6]=1
	c[1]=Vector2(int(held(3))-int(held(2)),int(held(1))-int(held(0))).limit_length()
	# Dash is a single press, sampled in interface.gd even between ticks.
	for i in [4,5,6,12,9]:
		if held(i):c[4]|=1<<[4,5,6,7,12,8,9].find(i)
	# On layouts with AltGr the OS may synthesize Ctrl alongside right Alt.
	# Preserve a crouch that was already held before the dash.
	if !held(7) or !(c[4]&4):altgr_ctrl=false
	if altgr_ctrl and !was_ducking:c[4]&=~4
