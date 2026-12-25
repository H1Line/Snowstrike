extends RefCounted
const save_path="user://winter.cfg"
const labels=["Вперёд","Назад","Влево","Вправо","Прыжок","Спринт","Подкат","Рывок","Зарядить / выбор снега","Помощь / зиплайн","Подобрать","Таблица","Бросить"]
var keys=[KEY_W,KEY_S,KEY_A,KEY_D,KEY_SPACE,KEY_SHIFT,KEY_CTRL,KEY_Q,KEY_R,KEY_E,KEY_F,KEY_TAB,0]
var values={"fx":true,"bob":true,"fov":77.0,"sensitivity":2.4,"volume":70,"retro":false,"screen":true,"nick":"Иней","ip":"127.0.0.1","port":"28998","team":-1}
func read():
	var f=ConfigFile.new()
	if OS.get_cmdline_user_args().has("--volatile"):return
	if f.load(save_path)==OK:
		for field in values:values[field]=f.get_value("game",field,values[field])
		var k=f.get_value("game","keys",keys)
		if k.size()==14:k.resize(13)
		if k.size()==keys.size():keys=k
func write():
	if OS.get_cmdline_user_args().has("--volatile"):return
	var f=ConfigFile.new()
	for field in values:f.set_value("game",field,values[field])
	f.set_value("game","keys",keys)
	f.save(save_path)

func apply(g):
	g.net.nick=values.nick.left(16)
	g.net.team=values.team
	AudioServer.set_bus_volume_db(0,linear_to_db(values.volume/100.0))
	DisplayServer.window_set_mode(DisplayServer.WINDOW_MODE_FULLSCREEN if values.screen else DisplayServer.WINDOW_MODE_WINDOWED)
	g.arena.Kit.set_retro(values.retro)
	if g.arena.sky:g.arena.sky.set_shader_parameter("retro",values.retro)
	g.get_viewport().scaling_3d_scale=.8 if values.retro else 1.0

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
	c[1]=Vector2.ZERO
	c[4]=0
	if stop:return
	if Input.is_key_pressed(KEY_V):c[4]|=256
	if held(10) and c[6]==0:c[6]=1
	c[1]=Vector2(int(held(3))-int(held(2)),int(held(1))-int(held(0))).limit_length()
	for i in [4,5,6,7,12,9]:
		if held(i):c[4]|=1<<[4,5,6,7,12,8,9].find(i)
