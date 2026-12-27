extends Control

var ui
var login=LineEdit.new()
var password=LineEdit.new()
var create=false

static func style_field(field,owner_ui):
	field.add_theme_font_override("font",owner_ui.font)
	field.add_theme_font_size_override("font_size",18)
	field.add_theme_color_override("font_color",owner_ui.snow)
	field.add_theme_color_override("font_placeholder_color",owner_ui.soft)
	for state in ["normal","focus","read_only"]:
		var style=StyleBoxFlat.new()
		style.bg_color=Color("1f1f1f")
		style.set_border_width_all(2)
		style.border_color=owner_ui.front.ICE if state=="focus" else owner_ui.front.EDGE
		style.content_margin_left=12
		field.add_theme_stylebox_override(state,style)

func setup(owner_ui):
	ui=owner_ui
	set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	mouse_filter=MOUSE_FILTER_IGNORE
	for field in [login,password]:
		var y=235 if field==login else 328
		field.position=Vector2(385,y)
		field.size=Vector2(382,48)
		field.max_length=16 if field==login else 128
		field.secret=field==password
		field.placeholder_text="Логин" if field==login else "Не меньше 8 символов"
		style_field(field,ui)
		add_child(field)
	login.text_submitted.connect(func(_value):password.grab_focus())
	password.text_submitted.connect(func(_value):submit())
	hide()

func open():
	show()
	password.clear()
	login.grab_focus()

func submit():
	if ui.g.accounts.busy:return
	ui.g.msg=""
	ui.g.accounts.run("register" if create else "login",{"name":login.text.strip_edges(),"password":password.text})
	password.clear()

func draw_form():
	var f=ui.front
	var wait=ui.g.accounts.busy
	ui.panel(0,0,1152,648,Color("131313c4"))
	f.box(341,81,470,484)
	f.Logo.draw(ui,515,93,3)
	f.mid("Создать аккаунт" if create else "Вход в игру",576,179,31,f.WHITE,true)
	f.label("ЛОГИН",385,222,14,f.DIM,true)
	f.label("ПАРОЛЬ",385,315,14,f.DIM,true)
	f.action("submit","Подключаемся…" if wait else ("Зарегистрироваться" if create else "Войти"),385,404,382,52,true)
	f.action("switch_account","У меня есть аккаунт" if create else "Создать аккаунт",385,474,382,44)
	f.action("quit","Выход",971,572,130,44)
