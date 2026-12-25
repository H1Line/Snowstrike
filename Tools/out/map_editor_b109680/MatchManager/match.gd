extends Node3D
const Body=preload("res://Player/player.tscn")
const C=preload("res://Inventory/catalog.gd")
const Arena=preload("res://Maps/arena.gd")
var net=preload("res://Networking/session.gd").new()
var rules=preload("res://GameModes/rules.gd").new()
var snow=preload("res://Snowballs/simulation.gd").new()
@export var assault_map:PackedScene
var arena
var probe_start=0
var capacity:int:
	get:return rules.assault.config.team_size*2 if rules.mode==3 else 10
var loot=preload("res://Inventory/supplies.gd").new()
var players={}
var phase="menu"
var dedicated=false
var tick=0
var last_packet=-1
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
signal feedback(data)
signal changed

func _ready():
	net.name="Net"
	add_child(net)
	net.request_join.connect(joined)
	net.left.connect(drop)
	net.lost.connect(func(why):on_disconnect.call_deferred(net.generation,why))
	net.input_received.connect(accept)
	net.synced.connect(func(d):
		if d.t>incoming.get("t",-1):incoming=d)
	net.event.connect(func(data):feedback.emit(data))
	snow.hit.connect(damage)
	snow.impact.connect(func(pos,k,s):say(["impact",pos,k,s]))
	rules.round_start.connect(respawn_all)
	rules.assault.changed.connect(func():important=true)
	rules.assault.horn_sound.connect(func():say(["horn"]))
	feedback.connect(func(data):
		if data[0]=="horn" and arena and arena.level and arena.level.horn:arena.level.horn.signal_use())
	rules.announce.connect(func(s):say(["text",s]))
	load_map(0)
	var args=OS.get_cmdline_user_args()
	probe=OS.has_feature("editor") and args.has("--probe")
	if OS.has_feature("editor") and args.has("--level"):assault_map=load(option("--level",""))
	dedicated=args.has("--server") or OS.has_feature("dedicated_server")
	var port=int(option("--port","28998"))
	if dedicated or args.has("--host"):
		bot_count=clampi(int(option("--bots","0")),0,9)
		chosen_map=clampi(int(option("--map","0")),0,3)
		chosen_mode=clampi(int(option("--mode","0" if args.has("--map") else "3")),0,4)
		host(port,true,args.has("--radmin"))
	elif args.has("--join"):
		connect_server(option("--join","127.0.0.1"),port)

func option(key,fallback):
	var a=OS.get_cmdline_user_args()
	return a[a.find(key)+1] if a.has(key) and a.find(key)+1<a.size() else fallback

func load_map(i):
	if arena!=null:
		if arena.index==i:return
		arena.free()
	arena=Arena.new()
	add_child(arena)
	arena.build(i,assault_map if i==4 else null)
	if arena.level and !arena.level.errors.is_empty():
		msg=arena.level.errors[0]
		print("MAP ",arena.level.errors)
		return
	rules.assault.bind(arena.level)
	loot.setup(arena)
	loot.assault=rules.assault if arena.level else null

func change(to):
	important=true
	phase=to
	changed.emit()
	print("STATE ",phase," #",serial," peers=",players.size()," tick=",tick)

func host(port,online,vpn_only=false,auto_port=false):
	if online and !net.open(true,"",port,dedicated,vpn_only,auto_port,rules.assault.config.team_size*2 if chosen_mode==3 else 10):
		msg="Проверьте Radmin VPN и порт" if vpn_only else "Порт занят или недоступен"
		if dedicated:get_tree().quit(1)
		return
	if online and net.port!=port:msg="Порт %d недоступен. Выбран UDP %d"%[port,net.port]
	if chosen_mode==3:chosen_map=4
	elif chosen_map==4:chosen_map=0
	load_map(chosen_map)
	if arena.level and !arena.level.errors.is_empty():
		net.close()
		if dedicated:get_tree().quit(1)
		return
	rules.reset(chosen_mode,true)
	change("lobby")
	if !dedicated:joined(1,net.nick,net.team)
	if !online:start()

func connect_server(ip,port):
	if net.open(false,ip,port):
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
	pending.clear()
	last_packet=-1
	seq=0
	serial=0
	snow.balls.clear()
	snow.clouds.clear()
	msg=why
	load_map(0)
	change("menu")

func add_player(id):
	var p=Body.instantiate()
	p.uid=id
	if arena.level:p.set_meta("front",arena.level)
	add_child(p)
	players[id]=p
	return p

func joined(id,n,t):
	if players.has(id):return
	# A late arrival fills a vacancy. Never move an existing player mid-match.
	var draw=rules.mode==3 and id>0
	if draw:t=-1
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
	if draw and phase=="play" and totals[0]==totals[1]:t=randi_range(0,1)
	if t<0 or totals[t]>=capacity*0.5:t=totals.find(totals.min())
	var p=add_player(id)
	if id>0:important=true
	p.nick=n if n!="" else "Иней"
	p.team=t
	spawn(p)
	if rules.mode==3 and phase=="play" and p.team==0 and rules.assault.lives==0:
		p.hp=0
		p.wait=.001
	if rules.mode==4 and phase=="play" and rules.prep<=0:
		p.hp=0
		p.wait=-1
	say(["text",p.nick+" входит в игру"])
	print("JOIN ",id," team=",t)
	if id>0 and phase=="lobby" and ((dedicated and !probe) or (probe and totals[0]+totals[1]>=1)):start()

func drop(id):
	rules.assault.votes.erase(id)
	if arena.level:arena.level.safe.erase(id)
	if !players.has(id):return
	for t in 2:
		if rules.flags[t]==id:rules.flags[t]=0
	say.call_deferred(["text",players[id].nick+" покидает игру"])
	players[id].free()
	players.erase(id)
	if dedicated and !probe and players.keys().all(func(k):return k<0):
		for p in players.values():p.free()
		players.clear()
		rules.reset(chosen_mode,true)
		change("lobby")

func spawn(p):
	if p.uid<0 and bot_brain:bot_brain.minds.erase(p.uid)
	var rank=0
	for other in players.values():
		if other==p:break
		if other.team==p.team:rank+=1
	if rules.mode==3:
		var marker=rules.assault.spawn_marker(p.team,rank)
		p.spawn(marker.global_position,marker.global_rotation.y)
		arena.level.safe[p.uid]=p.position
	else:p.spawn(arena.start(p.team,rank),PI/2 if p.team else -PI/2)
	if p.uid==net.local:
		local_cmd=[seq,Vector2.ZERO,p.yaw,0.0,0,p.slot,0]

func respawn_all():
	loot.reset()
	snow.balls.clear()
	snow.clouds.clear()
	for p in players.values():
		p.reset_kit()
		spawn(p)

func start():
	if !net.server:return
	bot_brain.minds.clear()
	serial+=1
	for id in players.keys():
		if id<0:
			players[id].free()
			players.erase(id)
	rules.reset(chosen_mode)
	rules.bases=arena.bases
	# Draw sides once per match, before bots fill the remaining places.
	if rules.mode==3 and !players.is_empty():
		var roster=players.values()
		roster.shuffle()
		var first=randi_range(0,1)
		for i in roster.size():roster[i].team=(i+first)%2
	if probe:
		probe_start=tick
		if rules.mode==3:rules.prep=.25
	for i in mini(capacity-players.size(),bot_count):
		joined(-1-i,["Юла","Кедр","Лис","Норд","Плюш","Мох","Фьорд","Вьюга","Шишка","Кедр"][i],-1)
	for p in players.values():
		p.kills=0
		p.deaths=0
		p.reset_kit()
	respawn_all()
	change("play")
	say(["start"])

func say(data):
	if net.online and net.server:net.notice.rpc(data)
	feedback.emit(data)

func damage(p,amount,source_id):
	if p.hp<=0:return
	p.hp=maxi(0,p.hp-amount)
	say(["hurt",p.uid,source_id])
	if p.hp==0:
		p.cancel_throw()
		p.deaths+=1
		p.wait=rules.assault.config.respawn_seconds if rules.mode==3 else 3.0
		var n="Сугроб"
		if players.has(source_id) and source_id!=p.uid:
			var other=players[source_id]
			other.kills+=1
			n=other.nick
		rules.eliminated(p)
		say(["out",p.position,n+"   ❄   "+p.nick])

func accept(id,commands):
	if !players.has(id) or phase!="play":return
	var p=players[id]
	for c in commands:
		var last=p.ack if p.queue.is_empty() else p.queue.back()[0]
		if preload("res://Networking/session.gd").valid(c,last,C.items.size()):
			if p.queue.size()>=6:p.queue.pop_front()
			p.queue.append(c)

func capture(p):
	seq+=1
	local_cmd[0]=seq
	if probe:
		var request=1
		var point=Vector2(p.position.x,p.position.z)
		var dest=Vector2(-64,-9) if p.team==rules.assault.attack else Vector2(-25,9)
		if p.bag.slice(1).max()>0 or loot.timers[1 if p.team==rules.assault.attack else 6]>0:
			var goal=rules.point(p.uid)
			dest=Vector2(goal.x,goal.z)
			request=8 if p.available()==0 else 0
		var walk=(dest-point).limit_length().rotated(p.yaw)
		local_cmd=[seq,walk,p.yaw,-.015,18 if seq%54<44 else 2,7,request]
	var captured=local_cmd.duplicate()
	local_cmd[6]=0
	return captured

func simulate(p):
	if p.uid==net.local:p.cmd=capture(p)
	elif p.uid<0 and bot_brain:
		if rules.inter>0 or rules.prep>0 or p.hp<=0:p.cmd[4]=0
		else:p.cmd=bot_brain.think(p,self)
	elif !p.queue.is_empty():
		p.cmd=p.queue.pop_front()
		p.idle_ticks=0
	else:
		if p.cmd[6]!=1:p.cmd[6]=0
		p.idle_ticks+=1
		if p.idle_ticks>12:
			p.cmd[1]=Vector2.ZERO
			p.cmd[4]=128
			p.cmd[6]=0
	p.ack=p.cmd[0]
	if rules.inter>0 or rules.prep>0:return
	if p.hp<=0:
		if p.wait>0:
			p.wait-=1.0/60
			if p.wait<=0:
				if rules.mode!=3 or rules.assault.can_respawn(p.team):
					spawn(p)
					if rules.mode==3:rules.assault.respawned(p.team)
				else:p.wait=.001
		return
	var c=p.cmd
	if arena.level:
		if c[4]&256:rules.assault.vote(p)
		if c[6]==1 and !p.using_object and arena.drift_at(p.position)<0:arena.level.interact(p)
		p.using_object=c[6]==1
	if loot.interact(p,c[6]==1):say(["gather",arena.drifts[p.pile],p.uid])
	p.equip(c)
	var prior=p.position
	p.move_local(c)
	if arena.level:arena.level.restrict(p,prior)
	var harm=p.effects.step(1.0/60)
	if harm:damage(p,harm,p.effects.source)
	if !arena.level and p.position.y < -6:damage(p,999,0)
	p.throw_tick(c[4],snow)

func _physics_process(_dt):
	tick+=1
	if !incoming.is_empty():
		receive(incoming)
		incoming={}
	if probe:
		probe_time+=1
		if probe_time>2400:
			print("PROBE TIMEOUT")
			get_tree().quit(2)
	if phase in ["menu","joining"]:return
	if net.server:
		if phase=="play":
			if rules.inter<=0 and rules.prep<=0:
				loot.tick(1./60)
				if arena.level:arena.level.tick(1./60)
			for p in players.values():simulate(p)
			if rules.inter<=0:snow.step(1.0/60,get_world_3d().direct_space_state,players)
			rules.step(1.0/60,players)
			if rules.winner>=0:
				change("end")
				say(["end"])
				remaining=1.75 if probe else (rules.assault.config.results_seconds if rules.mode==3 else 9.0)
		elif phase=="end":
			remaining-=1.0/60
			if remaining<=0:start()
		if net.online and (tick%3==0 or important):
			var states={}
			for p in players.values():
				if tick%30==0:p.ping=net.latency(p.uid)
				states[p.uid]=p.pack()
			net.publish({"t":tick,"p":states,"s":phase,"r":rules.pack(),"b":snow.snapshot(),"devices":arena.level.pack() if arena.level else [],"map_id":arena.level.signature if arena.level else "","l":loot.pack(),"c":snow.clouds,"m":arena.index,"i":serial,"w":remaining},important)
			important=false
	elif phase=="play" and players.has(net.local):
		var p=players[net.local]
		var c=capture(p)
		pending.append(c)
		if pending.size()>100:pending.pop_front()
		net.submit.rpc_id(1,pending.slice(maxi(0,pending.size()-4)))
		if p.hp>0 and rules.prep<=0 and rules.inter<=0:p.move_local(c)
	if probe and phase=="play" and tick%60==0:
		if arena.level:print("ROUND ",rules.round_no," attack=",rules.assault.attack," phase=",rules.assault.phase," lives=",rules.assault.lives)
		for p in players.values():print("TRACK ",p.uid," ",p.position," hp=",p.hp," status=",p.effects.times," ack=",p.ack," wind=",p.wind_ticks," shots=",p.shots," kind=",p.kind," bag=",p.bag," owned=",p.owned)
	if probe and serial>=2 and tick-probe_start>(210 if net.server else 60):
		print("PROBE DONE ",players.size())
		if has_method("shutdown"):call("shutdown")
		else:get_tree().quit()

func receive(d):
	if d.t<=last_packet:return
	last_packet=d.t
	load_map(d.m)
	if arena.level and (arena.level.errors.size() or d.get("map_id",null)!=arena.level.signature):
		leave("Карты не совпадают. Сверьте сборки")
		return
	var old_round=rules.round_no
	rules.read(d.r)
	if arena.level:arena.level.read(d.devices)
	rules.bases=arena.bases
	snow.balls=d.b
	snow.clouds=d.c
	loot.read(d.l)
	remaining=d.w
	for id in players.keys():
		if !d.p.has(id):
			players[id].free()
			players.erase(id)
	for id in d.p:
		var fresh=!players.has(id)
		var p=add_player(id) if fresh else players[id]
		var old=p.position+p.smooth
		var hp=p.hp
		p.receive(d.p[id])
		var reset=fresh or old_round!=rules.round_no or serial!=d.i or (hp<=0 and p.hp>0)
		if id==net.local:
			while !pending.is_empty() and pending[0][0]<=p.ack:pending.pop_front()
			if reset:
				pending.clear()
				local_cmd=[seq,Vector2.ZERO,p.yaw,p.pitch,0,p.slot,0]
			elif p.hp>0 and rules.prep<=0 and rules.inter<=0:
				for c in pending:p.move_local(c)
		p.smooth=Vector3.ZERO if reset or old.distance_to(p.position)>3 else old-p.position
	var next_game=serial!=d.i
	serial=d.i
	if next_game:probe_start=tick
	if next_game or d.s!=phase:change(d.s)

func _process(dt):
	if !net.server:
		for p in players.values():
			p.smooth=p.smooth.lerp(Vector3.ZERO,1.0-exp(-dt*(22 if p.uid==net.local else 14)))
