extends RefCounted

const RESOURCES=["fahrenheit","ice","cases"]
func amount_label(index,amount):
	if index==0:return "%d °F"%amount
	var forms=["льдинка","льдинки","льдинок"] if index==1 else ["кейс","кейса","кейсов"]
	var single=amount%10
	var form=2 if amount%100 in range(11,15) else (0 if single==1 else (1 if single in [2,3,4] else 2))
	return "%d %s"%[amount,forms[form]]

const LABELS=["Фаренгейты","Льдинки","Кейсы"]
var profile_open=false
var amounts=["100","10","1"]
var field=-1
var replace_digits=false
var note=""
var step=0
var deadline=0
var confirm=""
var target=0
var profile_target=0
var page=0
var gear_open=false
var gear_kind="weapon"

func reset():
	page=0
	profile_open=false
	field=-1
	note=""
	step=0
	confirm=""
	target=0
	profile_target=0
	gear_open=false
	gear_kind="weapon"

func hotkey(ui,event):
	if ui.screen not in ["play","pause","lobby","admin"] or !ui.g.can_manage():return false
	var code=event.physical_keycode if event.physical_keycode else event.keycode
	var now=Time.get_ticks_msec()
	if event.ctrl_pressed and event.shift_pressed and code==KEY_F12:
		step=1
		deadline=now+2000
		return true
	if profile_open and field>=0 and step==0:
		if code==KEY_BACKSPACE:
			amounts[field]="" if replace_digits else amounts[field].left(-1)
			replace_digits=false
			return true
		if code in [KEY_ENTER,KEY_KP_ENTER]:
			ui.idx=ui.rows.find("give/"+str(field))
			field=-1
			return true
		if code in [KEY_UP,KEY_DOWN]:
			field=-1
		elif code>=KEY_0 and code<=KEY_9 or code>=KEY_KP_0 and code<=KEY_KP_9:
			var digit=code-KEY_KP_0 if code>=KEY_KP_0 else code-KEY_0
			if replace_digits:amounts[field]=""
			replace_digits=false
			if amounts[field].length()<6:amounts[field]+=str(digit)
			return true
	if now>deadline:step=0
	if !step:return false
	if step==1 and code==KEY_9:
		step=2
		return true
	if step==2 and code==KEY_8:
		ui.show_page("play" if ui.screen=="admin" else "admin")
		return true
	step=0
	return false

func back(ui):
	if profile_open and confirm!="":
		confirm=""
		ui.idx=0
		ui.rows.clear()
	elif gear_open:
		gear_open=false
		ui.idx=0
		ui.rows.clear()
	elif profile_open:ui.show_page("admin")
	elif confirm=="":ui.show_page("play")
	else:ui.show_page("admin")

func choose(ui,action):
	var g=ui.g
	if !g.can_manage():return
	if action=="roster":
		page=1-page
		return
	if action=="cancel":
		back(ui)
		return
	if action=="profile":
		profile_open=true
		profile_target=0
		gear_open=false
		ui.idx=0
		ui.rows.clear()
		return
	if action.begins_with("player/"):
		profile_open=true
		profile_target=int(action.get_slice("/",1))
		gear_open=false
		gear_kind="weapon"
		note=""
		ui.idx=0
		ui.rows.clear()
		return
	if profile_open:
		choose_profile(ui,action)
		return
	if action=="apply" and confirm!="":
		g.manage(confirm,target)
		if ui.screen=="admin":ui.show_page("admin" if confirm=="kick" else "play")
	elif action=="start":g.request_start()
	elif action=="warmup" or action.begins_with("kick/"):
		confirm="warmup" if action=="warmup" else "kick"
		target=0 if confirm=="warmup" else int(action.get_slice("/",1))
		ui.idx=0
		ui.rows.clear()
		ui.zones.clear()

func draw(ui):
	var g=ui.g
	if !g.can_manage():return
	ui.panel(0,0,1152,648,Color("070f20a5"))
	if profile_open:
		if profile_target>0:draw_player_profile(ui,profile_target)
		else:draw_profile(ui,g.net.career)
		return
	if confirm!="":
		var player=g.players.get(target)
		if confirm=="kick" and !player:
			reset()
			ui.idx=0
		else:
			ui.card(292,216,568,216,ui.gold)
			ui.mid("Исключить игрока?" if player else "Вернуться к разминке?",576,269,25,ui.snow,ui.heavy)
			ui.mid(player.nick if player else "Текущий бой завершится без наград.",576,313,19,ui.soft)
			ui.button("cancel","Отмена",316,356,241,46)
			ui.button("apply","Исключить" if player else "В разминку",575,356,261,46,"",true)
			return
	ui.card(201,35,750,578,ui.gold)
	ui.txt("Управление матчем",230,86,28,ui.snow,ui.heavy)
	var status="РАЗМИНКА"
	if g.phase=="play":
		status="СЕКТОР "+String.chr(65+g.rules.assault.sector) if g.rules.mode==3 else "%02d:%02d"%[int(g.rules.time)/60,int(g.rules.time)%60]
	ui.right(status,920,84,17,ui.gold,ui.heavy)
	ui.txt("ИГРОКИ",234,129,14,ui.soft)
	ui.right("%d из %d"%[g.players.size(),g.capacity],435,129,14,ui.blue,ui.heavy)
	ui.txt("КОМАНДА",502,129,14,ui.soft)
	ui.right("ПИНГ",748,129,14,ui.soft)
	var y=141
	if g.players.size()>10:ui.button("roster","%d из 2"%(page+1),777,98,143,36)
	else:page=0
	for p in g.players.values().slice(page*10,page*10+10):
		var host=p.uid==g.leader
		var col=ui.teams[p.team]
		ui.plate(230,y,692,36,Color("25364d") if host else Color("1d2b40"))
		ui.plate(230,y,10,36,col)
		ui.txt(p.nick,248,y+24,17,ui.snow,null,HORIZONTAL_ALIGNMENT_LEFT,238)
		ui.txt(ui.Lobby.teams[p.team],502,y+24,16,col)
		ui.right("бот" if p.uid<0 else "%d мс"%p.ping,748,y+24,16,ui.soft)
		if host:ui.right("Ведущий",901,y+24,16,ui.gold)
		elif p.uid>0:
			if !g.accounts:ui.button("player/"+str(p.uid),"Выдать",776,y+2,68,32,"",true)
			ui.button("kick/"+str(p.uid),"Кик",849,y+2,71,32)
		else:ui.button("kick/"+str(p.uid),"Исключить",776,y+2,144,32)
		y+=39
	ui.button("cancel","Закрыть",230,549,156,44)
	if !g.accounts:ui.button("profile","Мой профиль",396,549,200,44)
	if g.phase=="lobby":ui.button("start","Начать матч",606,549,316,44,"",true)
	else:ui.button("warmup","Вернуться к разминке",606,549,316,44,"",true)
	ui.idx=mini(ui.idx,ui.rows.size()-1)

func choose_profile(ui,action):
	if profile_target>0:
		choose_player_profile(ui,action)
		return
	var profile=ui.g.net.career
	field=-1
	note=""
	if action=="apply" and confirm=="unlock":
		if profile.unlock_all():note="Все снегомёты и снежки открыты"
		back(ui)
	elif action=="unlock" and !profile.all_unlocked():
		confirm="unlock"
		ui.idx=0
		ui.rows.clear()
	elif action.begins_with("amount/"):
		field=int(action.get_slice("/",1))
		replace_digits=true
	elif action.begins_with("give/"):
		var i=int(action.get_slice("/",1))
		var amount=int(amounts[i])
		if amount<1:
			note="Введите количество от 1 до 999 999"
		elif profile.grant(RESOURCES[i],amount):
			note="+"+amount_label(i,amount)
		else:note="Не удалось выдать ресурсы"

func choose_player_profile(ui,action):
	field=-1
	if !ui.g.players.has(profile_target):
		note="Игрок отключился"
		return
	if gear_open:
		if action=="gear_back":
			gear_open=false
			confirm=""
			ui.idx=0
			ui.rows.clear()
		elif action.begins_with("tab/"):
			gear_kind=action.get_slice("/",1)
			ui.idx=0
			ui.rows.clear()
		elif action=="all":
			confirm="grant_all"
			ui.idx=0
			ui.rows.clear()
		elif action=="apply" and confirm=="grant_all":
			ui.g.manage("gift/all",profile_target)
			confirm=""
			note="Оружие и снежки открыты в профиле игрока"
		elif action.begins_with("grant_weapon/"):
			var id=int(action.get_slice("/",1))
			ui.g.manage("gift/weapon/"+str(id),profile_target)
			note="Выдано: "+ui.C.items[id].title
		elif action.begins_with("grant_snow/"):
			var id=int(action.get_slice("/",1))
			ui.g.manage("gift/snow/"+str(id),profile_target)
			note="Предмет открыт. Если круг заполнен, настрой его в снаряжении."
		elif action.begins_with("grant_gadget/"):
			var id=int(action.get_slice("/",1))
			ui.g.manage("gift/gadget/"+str(id),profile_target)
			note="Гаджет экипирован игроку"
		return
	if action=="gear":
		gear_open=true
		gear_kind="weapon"
		note=""
		ui.idx=0
		ui.rows.clear()
	elif action.begins_with("amount/"):
		field=int(action.get_slice("/",1))
		replace_digits=true
	elif action.begins_with("give/"):
		var i=int(action.get_slice("/",1))
		var amount=int(amounts[i])
		if amount<1 or amount>ui.g.net.career.GRANT_LIMIT:
			note="Введите количество от 1 до 999 999"
		else:
			ui.g.manage("gift/resource/"+str(i)+"/"+str(amount),profile_target)
			note="+"+amount_label(i,amount)

func draw_player_profile(ui,id):
	if !ui.g.players.has(id):
		ui.card(201,35,750,578,ui.gold)
		ui.mid("Игрок отключился",576,260,25,ui.snow,ui.heavy)
		ui.button("cancel","Назад",230,549,176,44)
		return
	var player=ui.g.players[id]
	if gear_open:
		draw_player_gear(ui,player)
		return
	ui.card(201,35,750,578,ui.gold)
	ui.txt("Выдать игроку",230,86,28,ui.snow,ui.heavy)
	ui.right(player.nick,920,84,18,ui.gold,ui.heavy)
	ui.txt("РЕСУРС",246,133,14,ui.soft)
	ui.right("ЗНАЧЕНИЕ",546,133,14,ui.soft)
	ui.txt("КОЛИЧЕСТВО",590,133,14,ui.soft)
	for i in RESOURCES.size():
		var y=146+i*58
		var tint=[ui.gold,ui.blue,ui.snow][i]
		ui.plate(230,y,692,52,Color("1d2b40"))
		ui.txt(LABELS[i],247,y+33,19,ui.snow)
		ui.right("В профиль",546,y+33,18,tint,ui.heavy)
		var selected=field==i
		ui.button("amount/"+str(i),amounts[i]+("▌" if selected else ""),580,y+5,158,42)
		if selected:ui.inset(580,y+5,158,42,ui.gold,ui.gold)
		ui.button("give/"+str(i),"Выдать",750,y+5,164,42,"",true)
	ui.txt("СНАРЯЖЕНИЕ",246,358,14,ui.soft)
	ui.panel(230,372,692,106,Color("1d2b40"))
	ui.txt("Оружие, снежки и гаджеты",248,412,19,ui.snow)
	ui.txt("Выдача сохранится в профиле игрока",248,450,16,ui.soft)
	ui.button("gear","Выбрать предмет",674,396,232,48,"",true)
	if note!="":ui.txt(note,232,516,16,ui.gold)
	else:ui.txt("Ресурсы и предметы сохраняются в профиле игрока.",232,516,16,ui.soft)
	ui.button("cancel","Назад",230,549,176,44)
	ui.idx=clampi(ui.idx,0,ui.rows.size()-1)

func draw_player_gear(ui,player):
	ui.card(201,35,750,578,ui.gold)
	ui.txt("Снаряжение игрока",230,86,28,ui.snow,ui.heavy)
	ui.right(player.nick,920,84,18,ui.gold,ui.heavy)
	if confirm=="grant_all":
		ui.card(278,214,596,220,ui.gold)
		ui.mid("Открыть всё оружие и снежки?",576,269,24,ui.snow,ui.heavy)
		ui.mid("Предметы сохранятся в профиле игрока.",576,313,18,ui.soft)
		ui.button("cancel","Отмена",302,356,252,46)
		ui.button("apply","Открыть всё",570,356,280,46,"",true)
		ui.idx=clampi(ui.idx,0,ui.rows.size()-1)
		return
	ui.button("tab/weapon","Снегомёты",230,111,205,40,"",gear_kind=="weapon")
	ui.button("tab/snow","Снежки",449,111,205,40,"",gear_kind=="snow")
	ui.button("tab/gadget","Гаджеты",668,111,238,40,"",gear_kind=="gadget")
	var ids=[]
	if gear_kind=="weapon":ids=ui.g.net.career.PRICE.keys()
	elif gear_kind=="snow":ids=ui.g.net.career.SPECIAL
	else:ids=ui.C.GADGETS
	var columns=2 if gear_kind=="gadget" else 3
	var width=330 if columns==2 else 214
	for i in ids.size():
		var row=floori(float(i)/columns)
		var column=i%columns
		var x=230+column*(width+16)
		var y=166+row*58
		var id=ids[i]
		var action="grant_weapon/" if gear_kind=="weapon" else ("grant_snow/" if gear_kind=="snow" else "grant_gadget/")
		ui.button(action+str(id),ui.C.short_names[id] if gear_kind=="snow" else ui.C.items[id].title,x,y,width,46,"",true)
	if gear_kind!="gadget":
		ui.button("all","Открыть всё оружие и снежки",230,395,676,48,"",true)
	if note!="":ui.txt(note,232,507,16,ui.gold)
	ui.button("gear_back","Назад к игроку",230,549,220,44)
	ui.idx=clampi(ui.idx,0,ui.rows.size()-1)

func draw_profile(ui,profile):
	if confirm=="unlock":
		ui.card(278,214,596,220,ui.gold)
		ui.mid("Открыть всё снаряжение?",576,269,24,ui.snow,ui.heavy)
		ui.mid("Снегомёты, снежки и рецепты останутся в профиле.",576,313,18,ui.soft)
		ui.button("cancel","Отмена",302,356,252,46)
		ui.button("apply","Открыть всё",570,356,280,46,"",true)
		return
	ui.card(201,35,750,578,ui.gold)
	ui.txt("Мой профиль",230,86,28,ui.snow,ui.heavy)
	ui.right(ui.g.players[ui.g.net.local].nick,920,84,18,ui.gold,ui.heavy)
	ui.txt("РЕСУРС",246,133,14,ui.soft)
	ui.right("БАЛАНС",546,133,14,ui.soft)
	ui.txt("КОЛИЧЕСТВО",590,133,14,ui.soft)
	for i in RESOURCES.size():
		var y=146+i*58
		var tint=[ui.gold,ui.blue,ui.snow][i]
		ui.plate(230,y,692,52,Color("1d2b40"))
		ui.txt(LABELS[i],247,y+33,19,ui.snow)
		ui.right(str(profile.get(RESOURCES[i]))+(" °F" if i==0 else ""),546,y+33,19,tint,ui.heavy)
		var selected=field==i
		var value=amounts[i]+("▌" if selected else "")
		ui.button("amount/"+str(i),value,580,y+5,158,42)
		if selected:ui.inset(580,y+5,158,42,ui.gold,ui.gold)
		ui.button("give/"+str(i),"Выдать",750,y+5,164,42,"",true)
	ui.txt("СНАРЯЖЕНИЕ",246,358,14,ui.soft)
	ui.panel(230,372,692,106,Color("1d2b40"))
	ui.txt("Снегомёты",248,412,19,ui.snow)
	ui.txt("Особые снежки",248,450,19,ui.snow)
	ui.right("%d из %d"%[profile.weapons.size(),profile.PRICE.size()],546,412,19,ui.blue,ui.heavy)
	ui.right("%d из %d"%[profile.crafted.size(),profile.SPECIAL.size()],546,450,19,ui.blue,ui.heavy)
	if profile.all_unlocked():ui.right("Всё открыто",894,432,19,ui.gold,ui.heavy)
	else:ui.button("unlock","Открыть всё",668,402,238,46,"",true)
	if profile.save_error:ui.txt("Не удалось сохранить профиль",232,516,17,ui.red)
	elif note!="":ui.txt(note,232,516,17,ui.gold)
	else:ui.txt("Выберите количество и нажмите «Выдать».",232,516,16,ui.soft)
	ui.button("cancel","Назад",230,549,176,44)
	ui.idx=clampi(ui.idx,0,ui.rows.size()-1)
