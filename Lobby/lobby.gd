extends RefCounted
const Address=preload("res://Networking/address.gd")
const teams=["Коралл","Лазурь","Авто"]
const levels=["Лёгкий","Средний","Эксперт"]
static func rows(g,screen):
	var s=g.settings
	var entries=[["Имя",s.nick,"nick"]] if screen=="practice" else []
	if screen=="connect":
		entries.append(["Код матча",g.ui.code,"code"])
	else:
		var title=g.Arena.titles[g.chosen_map]
		if g.chosen_map==4 and g.assault_map:
			title="Микрорайон" if g.assault_map.resource_path=="res://Maps/Neighbourhood.tscn" else "Своя карта"
		entries.append_array([["Карта",title,"map"],["Режим",g.rules.titles[g.chosen_mode],"mode"],["Боты","Выкл." if g.bot_count==0 else str(g.bot_count),"bots"],["Сложность",levels[g.difficulty],"level"]])
	entries.append(["Цвет команды",teams[posmod(s.team,3)],"team"])
	return entries

static func valid_code(code):
	if code.length()!=6:return false
	for c in code:
		if !"abcdefghijklmnopqrstuvwxyz123456789".contains(c):return false
	return true

static func begin(g,screen):
	var s=g.settings
	if screen in ["create","connect"]:
		if screen=="connect" and !valid_code(g.ui.code):
			g.msg="Введите 6 символов от a до z или от 1 до 9"
			return
		if !g.accounts:
			g.msg="Для частного матча войдите в аккаунт"
			return
		var data={"team":s.team}
		if screen=="create":data.config=[g.chosen_mode,g.chosen_map,g.bot_count,g.difficulty]
		else:data.code=g.ui.code
		g.practice=false
		g.accounts.run(screen,data)
		return
	if s.nick.strip_edges()=="":
		g.msg="Введите имя"
		return
	g.prefs.apply(g)
	g.prefs.write()
	g.practice=screen=="practice"
	g.net.team=-1 if screen in ["quick","queue"] else s.team
	if screen=="queue":
		var server=Address.parse(g.match_target,str(g.Matchmaking.PORT))
		if server.is_empty():g.msg="Проверьте адрес сервера матчмейкинга"
		else:g.connect_server(server.ip,server.port,g.ui.play_menu.selected)
	else:g.host(int(s.port),false)
