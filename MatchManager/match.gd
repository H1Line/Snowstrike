extends Node3D
const Body=preload("res://Player/player.tscn")
const C=preload("res://Inventory/catalog.gd")
const Career=preload("res://Inventory/career.gd")
const Arena=preload("res://Maps/arena.gd")
var net=preload("res://Networking/session.gd").new()
var rules=preload("res://GameModes/rules.gd").new()
var snow=preload("res://Snowballs/simulation.gd").new()
# Predict weapon feedback and hand trajectories without applying hits.
var predicted=preload("res://Snowballs/simulation.gd").new()
@export var assault_map:PackedScene
var arena
var probe_start=0
const Matchmaking=preload("res://Networking/matchmaking.gd")
var queue_service
var submatch=false
var accounts
var match_target=""
var capacity:int:
	get:return seats(rules.mode)
var players={}
var phase="menu"
var dedicated=false
var tick=0
var last_packet=-1
var arrival_tick=-1
var jitter=0.
var render_tick=-1.
const BASE_BUFFER=3.

var seq=0
var pending=[]
var remaining=0.0
var bot_count=0
var difficulty=1
var msg=""
var probe=false
var probe_time=0
var serial=0
var chosen_map=0
var chosen_mode=0
var local_cmd=[0,Vector2.ZERO,0.0,0.0,0,7,0]
var bot_brain=preload("res://Bots/coach.gd").new()
var incoming={}
var important=false
var team_requests={}
var leader=0
var practice=false
signal feedback(data)
signal changed

# One playback clock for all opponents. Slow down gently if the buffer runs
# low and allow a short coast through a missing packet instead of stopping.
func advance_clock(dt):
	if last_packet<0:return
	var target=last_packet-BASE_BUFFER-jitter
	var drift=target-render_tick
	var speed=clampf(1.+drift*.035,.91,1.12)
	render_tick=clampf(render_tick+dt*60.*speed,target-6.,last_packet+3.)

func sync_clock(stamp,reset):
	if reset or arrival_tick<0:
		jitter=0.
		render_tick=stamp-BASE_BUFFER
	else:
		var variation=absf((tick-arrival_tick)-(stamp-last_packet))
		jitter=lerpf(jitter,minf(5.,variation*1.5),.24 if variation>jitter else .035)
	arrival_tick=tick
	last_packet=stamp

func seats(mode):
	if mode==rules.MEGA:return 20
	return rules.assault.config.team_size*2 if mode==3 else 10

func room_for(id):
	return queue_service.assigned.get(id,self) if queue_service else self

func _ready():
	bind_simulation()
	if submatch:return
	net.name="Net"
	add_child(net)
	net.request_join.connect(register_player)
	net.request_start.connect(start_requested)
	net.request_build.connect(func(id,s,a,y,p):room_for(id).build_requested(id,s,a,y,p))
	net.request_supply.connect(func(id,s,a,t):room_for(id).supply_requested(id,s,a,t))
	net.request_deflect.connect(func(id,b,k):room_for(id).deflect_requested(id,b,k))
	net.request_admin.connect(admin_requested)
	net.left.connect(func(id):room_for(id).drop(id))
	net.lost.connect(func(why):on_disconnect.call_deferred(net.generation,why))
	net.input_received.connect(func(id,commands):room_for(id).accept(id,commands))
	net.synced.connect(func(d):
		if d.t>incoming.get("t",-1):incoming=d)
	net.event.connect(func(data):feedback.emit(data))
	configure_host()

func bind_simulation():
	predicted.preview_only=true
	snow.hit.connect(damage)
	snow.impact.connect(func(pos,k,s):say(["impact",pos,k,s]))
	rules.round_start.connect(respawn_all)
	rules.assault.changed.connect(func():important=true)
	rules.assault.horn_sound.connect(func():say(["horn"]))
	feedback.connect(func(data):
		if data[0]=="horn" and arena and arena.level and arena.level.horn:arena.level.horn.signal_use())
	rules.announce.connect(func(s):say(["text",s]))

func configure_host():
	load_map(0)
	var args=OS.get_cmdline_user_args()
	probe=OS.has_feature("editor") and args.has("--probe")
	if OS.has_feature("editor") and args.has("--level"):assault_map=load(option("--level",""))
	dedicated=args.has("--server") or OS.has_feature("dedicated_server")
	if dedicated and (args.has("--matchmaking") or OS.get_environment("MATCHMAKING")=="1"):
		queue_service=Matchmaking.new()
		queue_service.setup(self)
		net.matchmaking=true
	elif !dedicated:
		match_target=option("--match-host",Matchmaking.VPS)
	if dedicated:Engine.max_fps=60
	if accounts:return
	var port=int(option("--port",str(Matchmaking.PORT)))
	if dedicated or args.has("--host"):
		bot_count=clampi(int(option("--bots","0")),0,19)
		chosen_map=clampi(int(option("--map","0")),0,3)
		chosen_mode=clampi(int(option("--mode","0" if args.has("--map") else "3")),0,5)
		if queue_service:bot_count=0
		host(port,true,args.has("--radmin"),dedicated and !queue_service and !args.has("--port"))
	elif args.has("--join"):
		connect_server(option("--join","127.0.0.1"),port)

func option(key,fallback):
	var a=OS.get_cmdline_user_args()
	return a[a.find(key)+1] if a.has(key) and a.find(key)+1<a.size() else fallback

func load_map(i,staged=false):
	if arena!=null:
		if arena.index==i:return
		arena.free()
	arena=Arena.new()
	add_child(arena)
	var navigation=net.server and !(dedicated and i in [4,5])
	arena.build(i,assault_map if i==4 else null,navigation,staged)
	if arena.level and !arena.level.errors.is_empty():
		msg=arena.level.errors[0]
		print("MAP ",arena.level.errors)
		return
	rules.assault.bind(arena.level)

func change(to):
	if to=="end" and phase=="play" and queue_service:queue_service.reward(self)
	if to=="end" and phase=="play" and !practice and players.has(net.local) and !accounts:
		var player=players[net.local]
		net.career.finish(player.kills,rules.winner==player.team)
	if to!="end":net.career.last_reward=""
	important=true
	phase=to
	changed.emit()
	print("STATE ",phase," #",serial," peers=",players.size()," tick=",tick)

func host(port,online,vpn_only=false,auto_port=false):
	if online and !net.open(true,"",port,dedicated,vpn_only,auto_port,Matchmaking.MAX_PEERS if queue_service else seats(chosen_mode)):
		msg="Проверьте Radmin VPN и порт" if vpn_only else "Порт занят или недоступен"
		if dedicated:
			print("NET ",msg,". Укажите свободный UDP-порт через -- --port 28999 или запустите без --port.")
			get_tree().quit(1)
		return
	if online and net.port!=port:msg="Порт %d недоступен. Выбран UDP %d"%[port,net.port]
	if chosen_mode in [3,rules.MEGA]:chosen_map=Matchmaking.ARENAS[chosen_mode]
	elif chosen_map>=4:chosen_map=0
	load_map(chosen_map)
	if arena.level and !arena.level.errors.is_empty():
		net.close()
		if dedicated:get_tree().quit(1)
		return
	leader=0 if dedicated else 1
	warmup()
	if queue_service:
		print("Матчмейкинг готов. Автостарт через 30 с или раньше при полных командах, UDP ",net.port)
		return
	if online and (dedicated or vpn_only):
		net.discovery.advertise(net.Address.radmin(),net.port)
	if dedicated:
		print("Сервер готов. Ожидание игроков. Для остановки нажмите Ctrl+C.")
		var host_label="первый подключившийся игрок" if OS.get_cmdline_user_args().has("--host-first-client") else option("--host-ip","игрок на этом ПК")
		print("Старт через Esc → Играть. Ведущий: ",host_label)
		if !vpn_only:print("Этот ПК: 127.0.0.1:",net.port)
		for address in net.addresses:
			if address[1]!="127.0.0.1":print(address[0],": ",net.Address.format(address[1],net.port))
	if !dedicated:joined(1,net.nick,net.team,net.career.kit())
	if !online:start()

func connect_server(ip,port,mode=-1):
	practice=false
	if net.open(false,ip,port):
		net.match_mode=mode
		net.needed=seats(mode)
		last_packet=-1
		change("joining")
	else:msg="Проверьте адрес и порт"

func on_disconnect(generation,why):
	if generation==net.generation:leave(why)

func leave(why=""):
	net.close()
	incoming.clear()
	for p in players.values():p.free()
	players.clear()
	team_requests.clear()
	leader=0
	pending.clear()
	predicted.balls.clear()
	last_packet=-1
	arrival_tick=-1
	render_tick=-1.
	seq=0
	serial=0
	snow.balls.clear()
	snow.clouds.clear()
	snow.field.clear()
	msg=why
	load_map(0)
	change("menu")

func add_player(id):
	var p=Body.instantiate()
	p.uid=id
	if arena.level:p.set_meta("front",arena.level)
	if arena.index==5:p.floor_max_angle=deg_to_rad(46.)
	add_child(p)
	players[id]=p
	return p

func register_player(id,n,t,kit,mode):
	if queue_service:queue_service.register(self,id,n,kit,mode)
	elif rules.mode==rules.MEGA and phase!="lobby":net.remove_guest(id,"Мегабитва уже началась")
	elif mode>=0:net.remove_guest(id,"На этом сервере нет матчмейкинга")
	else:joined(id,n,t,kit)

func joined(id,n,t,kit=[]):
	if players.has(id):return
	# Honour explicit choices in hosted matches. Auto remains balanced per match.
	var draw=rules.mode==3 and id>0
	var preference=t
	if players.size()>=capacity:
		var bots=players.keys().filter(func(key):return key<0)
		if !bots.is_empty():
			if draw:
				var humans=[0,0]
				for other in players.values():
					if other.uid>0:humans[other.team]+=1
				var side=randi_range(0,1) if humans[0]==humans[1] else humans.find(humans.min())
				bots=bots.filter(func(key):return players[key].team==side)
			drop(bots[0])
	if players.size()>=capacity:return
	var totals=[0,0]
	for x in players.values():totals[x.team]+=1
	if draw and phase=="play" and t<0 and totals[0]==totals[1]:t=randi_range(0,1)
	if id>0:team_requests[id]=preference if preference in [0,1] and t==preference else -1
	if t<0 or totals[t]>=capacity*0.5:t=totals.find(totals.min())
	var p=add_player(id)
	if id>0:important=true
	p.nick=n if n!="" else "Иней"
	p.team=t
	p.configure(kit)
	spawn(p)
	if rules.mode==3 and phase=="play" and p.team==0 and rules.assault.lives==0:
		p.hp=0
		p.wait=.001
	if rules.mode==4 and phase=="play" and rules.prep<=0:
		p.hp=0
		p.wait=-1
	if !queue_service:say(["text",p.nick+" входит в игру"])
	print("JOIN ",id," team=",t)
	if dedicated and !queue_service and leader==0 and id>0:pick_leader()
	if probe and id>0 and phase=="lobby" and totals[0]+totals[1]>=1:start()

func pick_leader():
	leader=0
	var first_client=OS.get_cmdline_user_args().has("--host-first-client")
	for id in players:
		if id>0 and (first_client or net.from_host_machine(id,option("--host-ip",""))):
			leader=id
			print("Ведущий: ",players[id].nick)
			break
	important=true

func can_start():
	return phase=="lobby" and leader>0 and leader==net.local

func request_start():
	if !can_start():return
	if net.server:start_requested(net.local,serial)
	else:net.start_match.rpc_id(1,serial)

func supply_requested(id,match_serial,action,target):
	if !net.server or phase!="play" or serial!=match_serial or rules.mode!=rules.MEGA or rules.prep>0:return
	if !players.has(id) or players[id].hp<=0 or !target.is_finite() or action not in range(6):return
	arena.level.supply.request(self,players[id],action,target)

func build_requested(id,match_serial,action,yaw,pitch):
	if !net.server or phase!="play" or serial!=match_serial or rules.mode!=rules.MEGA or rules.prep>0:return
	if !players.has(id) or players[id].hp<=0 or action not in range(5):return
	if !is_finite(yaw) or !is_finite(pitch) or absf(yaw)>100 or absf(pitch)>1.55:return
	arena.level.timber.act(players[id],action,yaw,pitch,tick)

func deflect_requested(id,ball,key):
	if net.server and phase in ["play","lobby"] and players.has(id) and players[id].hp>0:
		snow.deflect(id,ball,key)

func start_requested(id,match_serial):
	if net.server and phase=="lobby" and id==leader and players.has(id) and match_serial==serial:
		start()

func can_manage():
	return phase in ["play","lobby"] and leader>0 and net.local==leader and players.has(leader)

func manage(action,target=0):
	if !can_manage():return
	if net.server:admin_requested(net.local,serial,action,target)
	else:net.manage.rpc_id(1,serial,action,target)

func admin_requested(id,match_serial,action,target):
	# A key sequence only opens the UI. Authority comes from the current host.
	if !net.server or id<=0 or id!=leader or !players.has(id) or match_serial!=serial:return
	if phase not in ["play","lobby"]:return
	if action.begins_with("gift/"):
		admin_gift(target,action)
		return
	match action:
		"warmup":
			if phase=="play":warmup()
		"kick":
			if target==leader or !players.has(target):return
			if target>0:net.remove_guest(target)
			drop(target)
			important=true

func admin_gift(target,action):
	if target<=0 or !players.has(target):return
	var parts=action.split("/")
	if parts.size()<2:return
	var kind=parts[1]
	var value=0
	var amount=0
	match kind:
		"resource":
			if parts.size()!=4:return
			value=int(parts[2])
			amount=int(parts[3])
			if value not in range(3) or amount<1 or amount>Career.GRANT_LIMIT:return
		"weapon","snow","gadget":
			if parts.size()!=3:return
			value=int(parts[2])
			if kind=="weapon" and !Career.PRICE.has(value):return
			if kind=="snow" and value not in Career.SPECIAL:return
			if kind=="gadget" and value not in C.GADGETS:return
		"all":
			if parts.size()!=2:return
		_:
			return
	if target==net.local:
		if !apply_local_gift(kind,value,amount):return
	else:
		if !net.online or !net.peer or !multiplayer.get_peers().has(target):return
		net.admin_profile_grant.rpc_id(target,kind,value,amount)
	apply_live_gift(target,kind,value)
	important=true

func apply_local_gift(kind,value,amount):
	if accounts:return false
	match kind:
		"resource":return net.career.grant(["fahrenheit","ice","cases"][value],amount)
		"all":return net.career.unlock_all()
		"weapon":return net.career.admin_unlock_weapon(value)
		"snow":return net.career.admin_unlock_snow(value)
		"gadget":return net.career.admin_equip_gadget(value)
	return false

func apply_live_gift(target,kind,value):
	if kind not in ["weapon","snow","gadget"] or !players.has(target):return
	var player=players[target]
	if kind=="snow":
		if value not in player.kinds:
			if player.kinds.size()>=C.WHEEL_SIZE-1:return
			player.kinds.append(value)
		player.bag[value]=maxi(player.bag[value],Career.SUPPLY[value])
		return
	var number=C.slot_for(value)
	var previous=C.at_slot(player.guns,number)
	if previous!=-1:player.guns.erase(previous)
	if value not in player.guns:player.guns.append(value)
	player.guns=C.loadout(player.guns)
	var current=C.at_slot(player.owned,number)
	player.owned.erase(current)
	player.owned=C.equipped(player.owned+[value])
	player.cancel_throw()
	player.refill=0.0
	player.switch_to(value)
	if kind=="gadget":player.charges=C.LIMIT.get(value,0)

func drop(id):
	if queue_service:queue_service.remove(id)
	if bot_brain:bot_brain.minds.erase(id)
	team_requests.erase(id)
	if arena.level:arena.level.safe.erase(id)
	if !players.has(id):return
	for t in 2:
		if rules.flags[t]==id:rules.flags[t]=0
	var farewell=["text",players[id].nick+" покидает игру"]
	players[id].free()
	players.erase(id)
	if !queue_service:say.call_deferred(farewell)
	elif phase=="play":say(farewell)
	if dedicated and id==leader:pick_leader()
	if dedicated and !probe and players.keys().all(func(k):return k<0):
		if submatch:
			set_physics_process(false)
			get_parent().queue_free()
			return
		warmup()
		if queue_service:queue_service.dirty=true

func spawn(p):
	if p.uid<0 and bot_brain:bot_brain.minds.erase(p.uid)
	var rank=0
	for other in players.values():
		if other==p:break
		if other.team==p.team:rank+=1
	if rules.mode==rules.MEGA:arena.level.deploy(p,rank)
	elif rules.mode==3:
		var marker=rules.assault.spawn_marker(p.team,rank)
		p.spawn(marker.global_position,marker.global_rotation.y)
		arena.level.safe[p.uid]=p.position
	else:p.spawn(arena.start(p.team,rank),PI/2 if p.team else -PI/2)
	if p.uid==net.local:
		local_cmd=[seq,Vector2.ZERO,p.yaw,0.0,0,p.slot,0]

func respawn_all(new_match=false):
	if new_match and rules.mode==rules.MEGA:
		arena.level.timber.clear()
		arena.level.supply.clear()
		arena.level.loot.clear()
	snow.balls.clear()
	snow.clouds.clear()
	snow.field.clear()
	for p in players.values():
		if new_match:p.reset_kit()
		spawn(p)

func clear_bots():
	bot_brain.minds.clear()
	for id in players.keys():
		if id<0:
			players[id].free()
			players.erase(id)

func warmup():
	clear_bots()
	rules.reset(chosen_mode,true)
	rules.bases=arena.bases
	if chosen_mode==rules.MEGA:arena.level.shrink(0.)
	remaining=0.0
	for p in players.values():
		p.kills=0
		p.deaths=0
	respawn_all(true)
	change("lobby")

func start():
	if !net.server:return
	clear_bots()
	serial+=1
	rules.reset(chosen_mode)
	if chosen_mode!=3 and !practice and !probe:rules.prep=3.5
	rules.bases=arena.bases
	# Keep selected sides, and balance random teams into the remaining seats.
	if rules.mode==rules.MEGA:
		arena.level.side=randi_range(0,3)
		arena.level.shrink(0.)
	if rules.mode in [3,rules.MEGA] and !players.is_empty():
		var totals=[0,0]
		var random_roster=[]
		for p in players.values():
			var choice=team_requests.get(p.uid,-1)
			if p.uid>0 and choice in [0,1] and totals[choice]<capacity/2:
				p.team=choice
				totals[choice]+=1
			else:random_roster.append(p)
		random_roster.shuffle()
		for p in random_roster:
			var side
			if totals[0]>=capacity/2:side=1
			elif totals[1]>=capacity/2:side=0
			elif totals[0]==totals[1]:side=randi_range(0,1)
			else:side=totals.find(totals.min())
			p.team=side
			totals[side]+=1
	if probe:
		probe_start=tick
		if rules.mode==3:rules.prep=.25
	if bot_count>0 and players.size()<capacity:arena.build_routes()
	for i in mini(capacity-players.size(),bot_count):
		joined(-1-i,["Юла","Кедр","Лис","Норд","Плюш","Мох","Фьорд","Вьюга","Шишка","Тайга","Лёд","Сова","Рысь","Буран","Снегирь","Сугроб","Янтарь","Искра","Скат"][i],-1,bot_brain.loadout(i))
	for p in players.values():
		p.kills=0
		p.deaths=0
	respawn_all(true)
	change("play")
	say(["start"])

func say(data):
	if net.online and net.server:
		if queue_service:
			for id in players:
				if id<0:continue
				if data[0]=="impact":net.impact_fx.rpc_id(id,data)
				else:net.notice.rpc_id(id,data)
		elif data[0]=="impact":net.impact_fx.rpc(data)
		else:net.notice.rpc(data)
	feedback.emit(data)

func damage(p,amount,source_id,headshot=false,cause=""):
	if p.hp<=0:return
	amount=mini(amount,p.hp)
	p.hp=maxi(0,p.hp-amount)
	if rules.mode==rules.MEGA and phase=="play":arena.level.supply.hit(self,p,source_id,amount)
	say(["hurt",p.uid,source_id,headshot])
	if p.hp==0:
		p.stop_recovery()
		p.cancel_throw()
		if phase=="lobby":
			p.wait=2.0
			return
		p.deaths+=1
		p.wait=rules.assault.config.respawn_seconds if rules.mode==3 else 3.0
		var n=("Метель" if rules.mode==rules.MEGA else "За пределами сектора") if source_id==0 else "Снег"
		if cause!="":n=cause
		if players.has(source_id) and source_id!=p.uid:
			var other=players[source_id]
			other.kills+=1
			n=other.nick
		rules.eliminated(p)
		var out=["out",p.position,n,source_id,p.nick,p.uid]
		if rules.mode==rules.MEGA and p.wait<0:
			arena.level.loot.drop(p)
			out.append(p.team)
		say(out)

func accept(id,commands):
	if !players.has(id) or phase not in ["play","lobby"]:return
	var p=players[id]
	if commands is PackedByteArray:
		commands=net.unpack_inputs(commands,p.ack if p.queue.is_empty() else p.queue.back()[0])
	for c in commands:
		var last=p.ack if p.queue.is_empty() else p.queue.back()[0]
		if preload("res://Networking/session.gd").valid(c,last,C.items.size()):
			# Replace continuous samples in place so bursts don't turn into input lag.
			# Never replace a release with a later camera angle.
			var q=p.queue
			if !q.is_empty():
				var prev=q[-2] if q.size()>1 else p.cmd
				var old=q.back()
				var release=prev[4]&16 and !(old[4]&16)
				var action=old[4]&(p.TAP|512|p.motion.ledge.PRESS|p.HEAL) or old[6]!=c[6] or old[5]!=c[5]
				if !release and !action and old[4]==c[4]:q.pop_back()
			if q.size()>=6:q.pop_front()
			q.append(c)

func capture(p):
	seq+=1
	local_cmd[0]=seq
	if probe:
		var goal=rules.point(p.uid)
		var dest=Vector2(goal.x,goal.z)
		var point=Vector2(p.position.x,p.position.z)
		var walk=(dest-point).limit_length().rotated(p.yaw)
		local_cmd=[seq,walk,p.yaw,-.015,18 if seq%54<44 else 2,7,0]
	var captured=local_cmd.duplicate()
	local_cmd[6]=0
	return captured

func predict(p,c):
	p.equip(c)
	var prior=p.position
	p.move_local(c)
	if arena.level:arena.level.restrict(p,prior)
	predicted.serial=c[0]-1
	p.throw_tick(c[4],predicted)
	if predicted.balls.is_empty():return
	for id in predicted.balls.keys():
		var a=predicted.balls[id]
		if a[6]<=snow.tick_time or snow.fly(a,snow.tick_time,get_world_3d().direct_space_state,p.team,players.values()):
			predicted.balls.erase(id)
			snow.balls.erase(-id)
			continue
		snow.balls[-id]=[a[0],a[3],a[1],null,0,a[5]]

func simulate(p):
	if p.uid==net.local:p.cmd=capture(p)
	elif p.uid<0 and bot_brain:
		if rules.inter>0 or rules.prep>0 or p.hp<=0:p.cmd[4]=0
		else:p.cmd=bot_brain.think(p,self)
	elif !p.queue.is_empty():
		p.cmd=p.queue.pop_front()
		p.idle_ticks=0
	else:
		p.cmd[4]&=~(p.motion.ledge.PRESS|p.HEAL|p.motion.DASH)
		if p.cmd[4]&p.TAP:p.cmd[4]&=~(p.TAP|16)
		if p.cmd[6]!=1:p.cmd[6]=0
		p.idle_ticks+=1
		if p.idle_ticks>12:
			p.cmd[1]=Vector2.ZERO
			p.cmd[4]=128
			p.cmd[6]=0
	# Only the server chooses the allowed rewind window. Reused commands
	# during a gap must not keep aiming at an increasingly old frame.
	if p.uid>1:
		var rtt_ticks=ceili(p.ping*.06)
		var age=tick-p.cmd[7] if p.cmd.size()==8 and !p.idle_ticks else 0
		p.view_age=clampi(age,0,mini(snow.MAX_REWIND,rtt_ticks+8))
	p.ack=p.cmd[0]
	if rules.inter>0 or rules.prep>0:return
	if p.hp<=0:
		if p.wait>0:
			p.wait-=1.0/60
			if p.wait<=0:
				if phase=="lobby" or rules.mode!=3 or rules.assault.can_respawn(p.team):
					if phase=="lobby":p.reset_kit()
					spawn(p)
					if rules.mode==3 and phase=="play":rules.assault.respawned(p.team)
				else:p.wait=.001
		return
	var c=p.cmd
	if arena.level:
		if c[6]==1 and !p.using_object:arena.level.interact(p)
		p.using_object=c[6]==1
	p.equip(c)
	var prior=p.position
	p.move_local(c)
	if arena.level:arena.level.restrict(p,prior)
	if rules.mode==rules.MEGA and p.motion.landing_speed>0:
		var fall=p.motion.landing_speed*p.motion.landing_speed/(2.*p.motion.cfg.gravity)
		if fall>6.:
			damage(p,ceili((fall-6.)*7.),0,false,"Падение")
			if p.hp<=0:return
	if arena.level and arena.level.outside_front(p.position):
		if p.outside_ticks%60==0:
			var amount=arena.level.DAMAGE[arena.level.phase] if rules.mode==rules.MEGA else rules.assault.config.outside_damage_per_second
			damage(p,amount,0)
		p.outside_ticks+=1
		if p.hp<=0:return
	else:p.outside_ticks=0
	var harm=p.effects.step(1.0/60)
	if harm:damage(p,harm,p.effects.source)
	if !arena.level and p.position.y < -6:damage(p,999,0)
	p.throw_tick(c[4],snow)

func _physics_process(_dt):
	tick+=1
	# Consume arrivals before simulation even when rendering runs below 60 FPS.
	if !submatch and net.online and net.peer:multiplayer.poll()
	if !incoming.is_empty():
		# Keep polling and replacing the pending snapshot during a staged load.
		if phase=="joining" and incoming.m==5 and DisplayServer.get_name()!="headless" and (arena.index!=5 or arena.level.staged):return
		receive(incoming)
		incoming={}
	if probe:
		probe_time+=1
		if probe_time>2400:
			print("PROBE TIMEOUT")
			get_tree().quit(2)
	if phase in ["menu","joining"]:return
	if net.server:
		if queue_service and !submatch:
			queue_service.maintenance(self)
			queue_service.update(self)
		if dedicated and players.is_empty():return
		if phase in ["play","lobby"] and !players.is_empty():
			if rules.inter<=0 and rules.prep<=0:
				if rules.mode==rules.MEGA:
					arena.level.shrink(rules.time)
					if phase=="play":
						arena.level.supply.step(self)
						arena.level.loot.step(tick)
				if arena.level:arena.level.tick(1./60)
			for p in players.values():simulate(p)
			if rules.inter<=0:snow.step(1.0/60,get_world_3d().direct_space_state,players)
			if phase=="play":rules.step(1.0/60,players)
			if phase=="play" and rules.winner>=0:
				change("end")
				say(["end"])
				remaining=1.75 if probe else (rules.assault.config.results_seconds if rules.mode==3 else 9.0)
		elif phase=="end":
			remaining-=1.0/60
			if remaining<=0:
				if queue_service:
					queue_service.finish(self)
					return
				elif net.online and !probe:warmup()
				else:start()
		if net.online and (tick%2==0 or important):
			var states={}
			for p in players.values():
				if p.uid>1 and (tick%12==0 or important):
					var sample=net.latency(p.uid)
					p.ping=sample if !p.ping else roundi(lerpf(p.ping,sample,.35))
				states[p.uid]=p.pack()
			net.publish({"t":tick,"p":states,"s":phase,"leader":leader,"r":rules.pack(),"b":snow.snapshot(),"field":snow.field.pack(),"devices":arena.level.pack() if arena.level else [],"map_id":arena.level.signature if arena.level else "","c":snow.clouds,"m":arena.index,"i":serial,"w":remaining},important)
			important=false
			if queue_service:net.flush_rooms()
			else:net.peer.host.flush()
	elif net.online and phase in ["play","lobby"] and players.has(net.local):
		var p=players[net.local]
		var c=capture(p)
		c.append(maxi(0,roundi(render_tick)))
		pending.append(c)
		if pending.size()>100:pending.pop_front()
		net.submit.rpc_id(1,net.pack_inputs(pending))
		net.peer.host.flush()
		if p.hp>0 and rules.prep<=0 and rules.inter<=0:predict(p,c)
	if probe and phase=="play" and tick%60==0:
		if arena.level:print("ROUND ",rules.round_no," attack=",rules.assault.attack," phase=",rules.assault.phase," lives=",rules.assault.lives)
		for p in players.values():print("TRACK ",p.uid," ",p.position," hp=",p.hp," status=",p.effects.times," ack=",p.ack," wind=",p.wind_ticks," shots=",p.shots," kind=",p.kind," bag=",p.bag," owned=",p.owned)
	if probe and serial>=2 and tick-probe_start>(210 if net.server else 60):
		print("PROBE DONE ",players.size())
		if has_method("shutdown"):call("shutdown")
		else:get_tree().quit()

func receive(d):
	if d.t<=last_packet:return
	sync_clock(d.t,serial!=d.i or phase!=d.s)
	load_map(d.m)
	if arena.level and (arena.level.errors.size() or d.get("map_id",null)!=arena.level.signature):
		leave("Карты не совпадают. Сверьте сборки")
		return
	var old_round=rules.round_no
	rules.read(d.r)
	if rules.mode==rules.MEGA:arena.level.shrink(rules.time)
	if arena.level:arena.level.read(d.devices)
	rules.bases=arena.bases
	snow.field.read(self,d.field)
	snow.balls=d.b
	for id in snow.balls.keys():
		var ball=snow.balls[id]
		if ball.size()>=5 and ball[3]==net.local:
			snow.balls[-ball[4]]=ball
			snow.balls.erase(id)
	predicted.balls.clear()
	snow.clouds=d.c
	remaining=d.w
	leader=d.get("leader",0)
	for id in players.keys():
		if !d.p.has(id):
			players[id].free()
			players.erase(id)
	for id in d.p:
		var fresh=!players.has(id)
		var p=add_player(id) if fresh else players[id]
		var old=p.position+p.smooth+p.remote_lead
		var hp=p.hp
		var warp=p.warp
		p.receive(d.p[id])
		if id==net.local and rules.mode==rules.MEGA and local_cmd[5] not in p.owned:
			local_cmd[5]=p.slot
		var reset=fresh or old_round!=rules.round_no or serial!=d.i or (d.s=="lobby" and phase!="lobby") or (hp<=0 and p.hp>0)
		if p.warp!=warp:reset=true
		if id==net.local:
			p.remote_lead=Vector3.ZERO
			if arena.level:arena.level.safe[id]=p.position
			while !pending.is_empty() and pending[0][0]<=p.ack:pending.pop_front()
			if reset:
				pending.clear()
				local_cmd=[seq,Vector2.ZERO,p.yaw,p.pitch,0,p.slot,0]
			elif p.hp>0 and rules.prep<=0 and rules.inter<=0:
				for c in pending:predict(p,c)
		else:
			p.remote_lead=Vector3.ZERO
			p.push_remote_state(d.t,reset)
			p.smooth=Vector3.ZERO
		if id==net.local:p.smooth=Vector3.ZERO if reset or old.distance_to(p.position)>3 else old-p.position
	var next_game=serial!=d.i
	serial=d.i
	if next_game:probe_start=tick
	if next_game or d.s!=phase:change(d.s)

const Outskirts=preload("res://Maps/outskirts.gd")
var warming=false
var warmed=false

func _exit_tree():
	if !submatch and (warming or warmed or (arena and arena.index==5)):Outskirts.release_props()

func prepare_map():
	if !warmed:warming=true

func _process(dt):
	if !submatch:
		var joining=phase=="joining" and DisplayServer.get_name()!="headless"
		var planned=incoming.get("m",-1)
		if joining and planned==-1 and net.match_mode>=0 and net.match_mode<Matchmaking.ARENAS.size():
			planned=Matchmaking.ARENAS[net.match_mode]
		var entering=joining and planned==5
		if joining and planned>=0 and planned<5 and arena.index!=planned:load_map(planned)
		if entering or queue_service:prepare_map()
		if warming:
			warmed=Outskirts.prepare_props()
			warming=!warmed
		if entering and warmed:
			if arena.index!=5:load_map(5,true)
			elif arena.level.staged:arena.level.advance_build()
	if !queue_service and net.online and net.server:net.discovery.announce(self)
	if !net.server:
		for p in players.values():
			var rate=48.0
			if p.uid==net.local:rate=clampf(28.0-float(p.ping)*.09,10.0,28.0)
			p.smooth=p.smooth.lerp(Vector3.ZERO,1.0-exp(-dt*rate))
