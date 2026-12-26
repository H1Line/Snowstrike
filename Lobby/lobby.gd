extends RefCounted
const Address=preload("res://Networking/address.gd")
const teams=["Коралл","Лазурь","Авто"]
const levels=["Лёгкий","Средний","Эксперт"]
static func rows(g,screen):
	var s=g.settings
	var entries=[["Имя",s.nick,"nick"]]
	if screen=="connect":
		entries.append_array([["Адрес",s.ip,"ip"],["Команда",teams[posmod(s.team,3)],"team"]])
	else:
		var title=g.Arena.titles[g.chosen_map]
		if g.chosen_map==4 and g.assault_map:
			title="Микрорайон" if g.assault_map.resource_path=="res://Maps/Neighbourhood.tscn" else "Своя карта"
		entries.append_array([["Карта",title,"map"],["Режим",g.rules.titles[g.chosen_mode],"mode"],["Боты","Выкл." if g.bot_count==0 else str(g.bot_count),"bots"],["Сложность",levels[g.difficulty],"level"]])
		entries.append(["Команда",teams[posmod(s.team,3)],"team"])
	if screen!="practice":entries.append(["Порт",s.port,"port"])
	if screen=="create" and g.ui.has_vpn:
		entries.append(["Сеть","Только Radmin VPN" if g.ui.vpn_only else "Все сети","network"])
	return entries
static func begin(g,screen,room=null):
	var s=g.settings
	if screen=="connect" and room==null:
		var target=Address.parse(s.ip,s.port)
		if target.is_empty():
			g.msg="Проверьте адрес хоста и порт от 1 до 65535"
			return
		s.ip=target.ip
		s.port=str(target.port)
	if room==null and screen in ["create","connect"] and (!s.port.is_valid_int() or int(s.port)<1 or int(s.port)>65535):
		g.msg="Порт должен быть от 1 до 65535"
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
	elif room!=null:g.connect_server(room.ip,room.port)
	elif screen=="connect":g.connect_server(s.ip.strip_edges(),int(s.port))
	elif screen=="create":g.host(int(s.port),true,g.ui.vpn_only,true)
	else:g.host(int(s.port),false)
