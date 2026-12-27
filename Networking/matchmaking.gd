extends RefCounted

# One dedicated instance hosts one game at a time. Waiting peers have no
# player body, no leader permissions and receive only queue status.
const VPS="31.76.27.247"
const PORT=28998
const ARENAS=[0,2,1,4,0,5]
const MAX_PEERS=60
var waiting={}
var dirty=false
var solo=false
var room_port=0
var room_code=""
var next_status=0
var reporting=false
var rpc
var service=""
var users={}
var checking={}
var next_check=0
var saving=0
const DRAIN="/tmp/snowstrike-drain"
const IDLE="/tmp/snowstrike-idle"
const FREE="/tmp/snowstrike-free"

func marker(path,enabled):
	if FileAccess.file_exists(path)==enabled:return
	if enabled:
		var file=FileAccess.open(path,FileAccess.WRITE)
		if file:file.close()
	else:DirAccess.remove_absolute(path)

# Only the managed Linux containers participate in rolling updates.
func maintenance(g):
	if !rpc or OS.get_name()!="Linux" or Time.get_ticks_msec()<next_check:return
	next_check=Time.get_ticks_msec()+500
	if room_port:
		if room_code=="" and Time.get_ticks_msec()>35000:
			g.get_tree().quit()
			return
		if !reporting and Time.get_ticks_msec()>=next_status:
			reporting=true
			next_status=Time.get_ticks_msec()+5000
			await rpc.request({"op":"room_status","service":service,"port":room_port,"code":room_code})
			reporting=false
		return
	marker("/tmp/snowstrike-ready",true)
	var requested=FileAccess.file_exists(DRAIN) and Time.get_unix_time_from_system()-FileAccess.get_modified_time(DRAIN)<90
	var empty=g.players.is_empty() and waiting.is_empty() and checking.is_empty() and saving==0
	g.net.draining=requested and empty
	marker(FREE,empty)
	marker(IDLE,g.net.draining)

func setup(g):
	if OS.get_cmdline_user_args().has("--room"):room_port=int(g.option("--port","0"))
	solo=OS.get_environment("SOLO")=="1"
	var key_path=OS.get_environment("ACCOUNT_KEY")
	if key_path=="":
		if room_port:g.get_tree().quit(1)
		return
	service=FileAccess.get_file_as_string(key_path).strip_edges()
	if service.length()!=64:
		push_error("Missing account service key")
		g.get_tree().quit(1)
		return
	rpc=preload("res://Networking/account_rpc.gd").new()
	rpc.address=OS.get_environment("ACCOUNT_HOST")
	g.add_child(rpc)

func register(g,id,nick,kit,mode):
	if g.net.draining:
		g.net.remove_guest(id,"Обновление сервера. Повторите поиск через минуту")
		return
	if !rpc:
		enqueue(g,id,nick,kit,mode)
		return
	if checking.has(id) or users.has(id):return
	if kit.size()!=1 or !(kit[0] is String) or kit[0].length()!=64 or (mode!=-1 if room_port else mode not in range(ARENAS.size())):
		g.net.remove_guest(id,"Войдите в аккаунт и используйте поиск игры")
		return
	checking[id]=true
	var response=await rpc.request({"op":"room_redeem" if room_port else "redeem","port":room_port,"service":service,"token":kit[0]})
	if !checking.erase(id) or !g.multiplayer.get_peers().has(id):return
	if !response.has("uid") or int(response.uid) in users.values():
		g.net.remove_guest(id,response.get("error","Аккаунт уже в игре"))
		return
	var loadout=[response.kit[0].map(func(i):return int(i)),response.kit[1].map(func(i):return int(i))]
	if room_port:
		var reason=enter_room(g,id,response,loadout)
		if reason!="":
			g.net.remove_guest(id,reason)
			return
	else:enqueue(g,id,response.name,loadout,mode)
	users[id]=int(response.uid)

func enter_room(g,id,entry,kit):
	var side=int(entry.team)
	if !entry.config.is_empty():
		if room_code!="":return "Сервер уже занят"
		g.chosen_mode=int(entry.config[0])
		g.chosen_map=int(entry.config[1])
		g.bot_count=int(entry.config[2])
		g.difficulty=int(entry.config[3])
		g.load_map(g.chosen_map)
		if g.arena.level and !g.arena.level.errors.is_empty():return "Не удалось загрузить карту"
		g.warmup()
		g.leader=id
		room_code=entry.code
		next_status=0
	elif room_code!=entry.code or !g.players.has(g.leader):return "Матч закрыт"
	elif g.phase=="end" or (g.phase!="lobby" and g.rules.mode==g.rules.MEGA):return "Дождитесь разминки"
	var team=g.players.values().filter(func(p):return p.team==side)
	if team.size()>=g.capacity/2:
		var bots=team.filter(func(p):return p.uid<0)
		if bots.is_empty():return "Команда заполнена. Выберите другой цвет"
		g.drop(bots[0].uid)
	g.joined(id,entry.name,side,kit)
	return ""

func close_room(g):
	room_code=""
	next_status=0
	g.leader=0
	for id in g.players.keys():
		if id>0:
			g.net.remove_guest(id,"Ведущий закрыл матч")
			g.drop(id)
	if OS.get_cmdline_user_args().has("--room"):
		await g.get_tree().create_timer(.4).timeout
		g.get_tree().quit()


func reward(g):
	if !rpc:return
	saving+=1
	var rows=[]
	var recipients=users.duplicate()
	for id in g.players:
		if !users.has(id):continue
		var p=g.players[id]
		rows.append([users[id],p.kills,p.team==g.rules.winner])
	var request={"op":"results","service":service,"game":Crypto.new().generate_random_bytes(16).hex_encode(),"rows":rows}
	for attempt in 3:
		var result=await rpc.request(request)
		if result.has("ok"):
			saving-=1
			for id in recipients:
				if users.get(id)==recipients[id] and g.players.has(id):g.net.notice.rpc_id(id,["reward"])
			return
		await g.get_tree().create_timer(1.+attempt).timeout
	saving-=1
	push_error("Could not save match results")

func enqueue(g,id,nick,kit,mode):
	if g.players.has(id) or waiting.has(id):return
	if mode<0 or mode>=ARENAS.size():
		g.net.remove_guest(id,"Это сервер матчмейкинга. Используйте поиск игры")
		return
	waiting[id]=[mode,nick,kit]
	dirty=true

func remove(id):
	users.erase(id)
	checking.erase(id)
	if waiting.erase(id):dirty=true

func update(g):
	if !dirty:return
	dirty=false
	var groups={}
	var ready=-1
	# Dictionary iteration preserves arrival order. The first team pair
	# that fills its roster is next, even when another match is running.
	for id in waiting:
		var mode=waiting[id][0]
		if !groups.has(mode):groups[mode]=[]
		groups[mode].append(id)
		if ready<0 and groups[mode].size()==(1 if solo else g.seats(mode)):ready=mode
	if ready>=0 and g.phase=="lobby" and g.players.is_empty():
		g.chosen_mode=ready
		g.chosen_map=ARENAS[ready]
		g.load_map(g.chosen_map)
		var roster=groups[ready].slice(0,1 if solo else g.seats(ready))
		if g.arena.level and !g.arena.level.errors.is_empty():
			for id in roster:
				remove(id)
				g.net.remove_guest(id,"Сервер не смог загрузить карту")
			return
		g.warmup()
		for id in roster:
			var entry=waiting[id]
			waiting.erase(id)
			g.joined(id,entry[1],-1,entry[2])
		if solo:g.bot_count=g.seats(ready)-1
		g.start()
		dirty=true
		return
	for id in waiting:
		var mode=waiting[id][0]
		var need=1 if solo else g.seats(mode)
		var count=groups[mode].size()
		g.net.notice.rpc_id(id,["queue",mode,mini(count,need),need,count>=need and g.phase!="lobby"])

func finish(g):
	for id in g.players.keys():
		if id<0:continue
		g.net.remove_guest(id,"")
		g.drop(id)
	dirty=true
