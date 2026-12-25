extends RefCounted
const Address=preload("res://Networking/address.gd")
const teams=["Коралл","Лазурь","Авто"]
const levels=["Лёгкий","Средний","Эксперт"]
static func rows(g,screen):
	var s=g.settings
	var entries=[["Имя",s.nick,"nick"]]
	if screen=="connect":
		entries.append(["Адрес",s.ip,"ip"])
	else:
		entries.append_array([["Карта",("Своя карта" if g.chosen_map==4 and g.assault_map else g.Arena.titles[g.chosen_map]),"map"],["Режим",g.rules.titles[g.chosen_mode],"mode"],["Боты",str(g.bot_count),"bots"],["Сложность",levels[g.difficulty],"level"]])
		if g.chosen_mode!=3:entries.append(["Команда",teams[s.team],"team"])
	if screen!="practice":entries.append(["Порт",s.port,"port"])
	if screen=="create" and g.ui.has_vpn:
		entries.append(["Сеть","Только Radmin VPN" if g.ui.vpn_only else "Все сети","network"])
	return entries
static func begin(g,screen):
	var s=g.settings
	if screen=="connect":
		var target=Address.parse(s.ip,s.port)
		if target.is_empty():
			g.msg="Проверьте адрес хоста и порт от 1 до 65535"
			return
		s.ip=target.ip
		s.port=str(target.port)
	if screen!="practice" and (!s.port.is_valid_int() or int(s.port)<1 or int(s.port)>65535):
		g.msg="Порт должен быть от 1 до 65535"
		return
	if s.nick.strip_edges()=="":
		g.msg="Введите имя"
		return
	g.prefs.apply(g)
	g.prefs.write()
	if screen=="connect" or g.chosen_mode==3:g.net.team=-1
	if screen=="connect":g.connect_server(s.ip.strip_edges(),int(s.port))
	elif screen=="create":g.host(int(s.port),true,g.ui.vpn_only,true)
	else:g.host(int(s.port),false)
