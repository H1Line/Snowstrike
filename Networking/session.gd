extends Node
signal lost(reason)
signal request_join(id,nick,team,kit,mode)
signal request_supply(id,serial,action,target)
signal request_build(id,serial,action,yaw,pitch)
signal request_deflect(id,ball,key)
signal request_start(id,serial)
signal request_admin(id,serial,action,target)
signal left(id)
signal synced(packet)
signal event(data)
signal input_received(id,commands)
var peer:ENetMultiplayerPeer
var server=true
var online=false
var local=1
var career=preload("res://Inventory/career.gd").new()
var nick="Север"
var team=-1
var joining=false
const Address=preload("res://Networking/address.gd")
const WAIT_MS=10000
var deadline=0
var stage=""
var port=0
var destination=""
var lookup=IP.RESOLVER_INVALID_ID
var addresses=[]
var generation=0
var internet=preload("res://Networking/internet.gd").new()
var discovery=preload("res://Networking/discovery.gd").new()
var restricted=false
var removing={}
var match_mode=-1
var ticket=""
var found=0
var needed=10
var busy=false
var fill_at=0
var matchmaking=false
var draining=false

func _exit_tree():
	discovery.close()
	internet.finish()

func fail(reason):
	if !online or server:return
	print("NET ",stage," ",reason)
	online=false
	joining=false
	lost.emit(reason)

func _process(_delta):
	internet.poll()
	if !joining:return
	if Time.get_ticks_msec()>=deadline:
		if lookup!=IP.RESOLVER_INVALID_ID:fail("Не удалось определить IP по имени")
		elif local!=0:fail("Хост не прислал состав матча. Сверьте версии игры")
		else:fail("Нет ответа за 10 с. Проверьте сеть и UDP-порт хоста")
		return
	if lookup==IP.RESOLVER_INVALID_ID:return
	var status=IP.get_resolve_item_status(lookup)
	if status==IP.RESOLVER_STATUS_WAITING:return
	var ip=IP.get_resolve_item_address(lookup)
	clear_lookup()
	if !ip.is_valid_ip_address():fail("Не удалось определить IP по имени")
	elif !dial(ip):fail("Ошибка подключения к серверу")

func clear_lookup():
	if lookup!=IP.RESOLVER_INVALID_ID:
		IP.erase_resolve_item(lookup)
		lookup=IP.RESOLVER_INVALID_ID

func _ready():
	multiplayer.peer_connected.connect(func(id):
		# A status check never registers a player or joins a queue.
		if server and matchmaking and !draining:
			multiplayer.send_bytes(match_hello(),id,MultiplayerPeer.TRANSFER_MODE_RELIABLE,STATUS_CHANNEL))
	multiplayer.connected_to_server.connect(func():
		if !joining:return
		local=multiplayer.get_unique_id()
		stage="Вход в матч"
		print("NET connected, registering")
		if match_mode>=0:register.rpc_id(1,nick,-1,[ticket] if ticket!="" else career.kit(),match_mode)
		else:register.rpc_id(1,nick,team,career.kit()))
	multiplayer.server_disconnected.connect(func():fail("Связь с сервером потеряна"))
	multiplayer.connection_failed.connect(func():fail("Нет ответа. Проверьте адрес и UDP-порт хоста"))
	multiplayer.peer_disconnected.connect(func(id):
		removing.erase(id)
		if server:left.emit(id))

func open(host,ip,requested_port,dedicated=false,vpn_only=false,auto_port=false,slots=10):
	close()
	if requested_port<1 or requested_port>65535:return false
	server=host
	port=requested_port
	local=1 if host and !dedicated else 0
	if !host:
		var target=Address.parse(ip,str(port))
		if target.is_empty():
			close()
			return false
		port=target.port
		destination=Address.format(target.ip,port)
		joining=true
		online=true
		deadline=Time.get_ticks_msec()+WAIT_MS
		if target.ip.is_valid_ip_address():
			if dial(target.ip):return true
		else:
			stage="Поиск адреса"
			lookup=IP.resolve_hostname_queue_item(target.ip)
			if lookup!=IP.RESOLVER_INVALID_ID:return true
		close()
		return false
	addresses=Address.local_addresses()
	restricted=vpn_only
	if vpn_only:
		if addresses[0][0]!="Radmin VPN":
			close()
			return false
		addresses.resize(1)
	var bind_ip=addresses[0][1] if vpn_only else "*"
	# Check occupied ports before ENet logs a host creation error.
	if dedicated or auto_port:
		var socket=PacketPeerUDP.new()
		if socket.bind(port,bind_ip)!=OK:
			print("NET UDP ",port," занят или недоступен. Возможно, сервер уже запущен.")
			if !auto_port:
				close()
				return false
			port=0
			if dedicated:
				for candidate in range(requested_port+1,mini(requested_port+10,65536)):
					if socket.bind(candidate,bind_ip)==OK:
						port=candidate
						break
		socket.close()
	var max_peers=slots if dedicated else slots-1
	peer=ENetMultiplayerPeer.new()
	peer.set_bind_ip(bind_ip)
	var err=peer.create_server(port,max_peers)
	if err!=OK and auto_port and port!=0:
		peer=ENetMultiplayerPeer.new()
		peer.set_bind_ip(bind_ip)
		err=peer.create_server(0,max_peers)
	if err==OK:port=peer.host.get_local_port()
	if err!=OK or port<=0:
		print("NET failed to bind UDP ",requested_port)
		close()
		return false
	print("NET listening UDP ",port," Radmin only=",vpn_only)
	attach_peer()
	return true

func dial(ip):
	stage="Ожидание ответа хоста"
	peer=ENetMultiplayerPeer.new()
	var vpn=Address.radmin() if ip.begins_with("26.") else ""
	var source_port=0
	if vpn!="":
		# ENet only applies the client bind address with a non-zero source port.
		var socket=PacketPeerUDP.new()
		if socket.bind(0,vpn)==OK:
			source_port=socket.get_local_port()
			socket.close()
			peer.set_bind_ip(vpn)
	var err=peer.create_client(ip,port,0,0,0,source_port)
	if err!=OK and source_port!=0:
		peer=ENetMultiplayerPeer.new()
		source_port=0
		err=peer.create_client(ip,port)
	if err!=OK:
		return false
	print("NET connecting UDP ",port," Radmin bind=",source_port!=0)
	attach_peer()
	return true

func attach_peer():
	multiplayer.server_relay=false
	multiplayer.multiplayer_peer=peer
	online=true

func close():
	generation+=1
	match_mode=-1
	ticket=""
	found=0
	needed=10
	busy=false
	fill_at=0
	discovery.close()
	internet.stop()
	restricted=false
	online=false
	joining=false
	clear_lookup()
	stage=""
	addresses.clear()
	chunks.clear()
	removing.clear()
	if peer:
		multiplayer.multiplayer_peer=OfflineMultiplayerPeer.new()
		peer.close()
	peer=null
	server=true
	local=1

@rpc("any_peer","call_remote","reliable")
func register(n:String,t:int,kit:Array,mode:int=-1):
	var id=multiplayer.get_remote_sender_id()
	if server and !removing.has(id):
		request_join.emit(id,n.left(16).strip_edges(),clampi(t,-1,1),kit,mode)

func remove_guest(id,reason="Ведущий исключил вас из матча"):
	if !server or !online or !multiplayer.get_peers().has(id):return
	# The roster changes immediately. Allow the client to read the reason and leave
	# before force-closing a transport that did not respond.
	var connection=peer.get_peer(id)
	removing[id]=connection
	notice.rpc_id(id,["removed",reason])
	peer.host.flush()
	await get_tree().create_timer(.75).timeout
	if removing.get(id)!=connection:return
	removing.erase(id)
	if multiplayer.get_peers().has(id):peer.disconnect_peer(id,true)

func from_host_machine(id,host_ip):
	if !online or !server or !multiplayer.get_peers().has(id):return false
	var ip=peer.get_peer(id).get_remote_address().trim_prefix("::ffff:")
	if host_ip!="":return ip==host_ip
	return ip in ["127.0.0.1","::1"] or ip in IP.get_local_addresses()

@rpc("any_peer","call_remote","reliable")
func start_match(serial:int):
	if server:request_start.emit(multiplayer.get_remote_sender_id(),serial)

@rpc("any_peer","call_remote","reliable")
func supply(serial:int,action:int,target:Vector2):
	if server:request_supply.emit(multiplayer.get_remote_sender_id(),serial,action,target)

@rpc("any_peer","call_remote","reliable")
func build(serial:int,action:int,yaw:float,pitch:float):
	if server:request_build.emit(multiplayer.get_remote_sender_id(),serial,action,yaw,pitch)

@rpc("any_peer","call_remote","reliable")
func manage(serial:int,action:String,target:int):
	if server:request_admin.emit(multiplayer.get_remote_sender_id(),serial,action,target)

@rpc("authority","call_remote","reliable")
func admin_profile_grant(kind:String,value:int,amount:int):
	if career.remote:return
	if server or !online or multiplayer.get_remote_sender_id()!=1:return
	var applied=false
	match kind:
		"resource":
			if value in range(3):applied=career.grant(["fahrenheit","ice","cases"][value],amount)
		"all":applied=career.unlock_all()
		"weapon":applied=career.admin_unlock_weapon(value)
		"snow":applied=career.admin_unlock_snow(value)
		"gadget":applied=career.admin_equip_gadget(value)
	if applied:event.emit(["text","Администратор выдал награду в профиль"])

@rpc("any_peer","call_remote","unreliable_ordered",1)
func submit(commands:Array):
	if server and commands.size()<=4:
		input_received.emit(multiplayer.get_remote_sender_id(),commands)

@rpc("any_peer","call_remote","reliable")
func deflect(ball:int,key:int):
	if server:request_deflect.emit(multiplayer.get_remote_sender_id(),ball,key)

const PROTOCOL=13
const MAX_COMMAND=preload("res://Inventory/catalog.gd").MAX_COMMAND
const STATUS_CHANNEL=4
static func match_hello():
	return ("SNOWSTRIKE/QUEUE/%d"%PROTOCOL).to_ascii_buffer()

var chunks={}
@rpc("authority","call_remote","reliable",3)
func transition(data:PackedByteArray):
	snapshot(data)

func snapshot(data):
	if !online or server or local==0:return
	var packet=bytes_to_var(data.decompress_dynamic(262144,FileAccess.COMPRESSION_DEFLATE))
	if !(packet is Dictionary) or !(packet.get("p") is Dictionary) or !packet.p.has(local):return
	if packet.get("protocol",1)!=PROTOCOL:
		fail("Версии игры не совпадают. Обновите игру и сервер")
		return
	if match_mode>=0 and packet.get("queue_mode",-1)!=match_mode:
		fail("Сервер не поддерживает выбранный режим поиска")
		return
	joining=false
	synced.emit(packet)

# All rooms share the same ENet host. Flush once after all physics callbacks.
var flush_pending=false
func flush_rooms():
	if flush_pending:return
	flush_pending=true
	flush_server.call_deferred()

func flush_server():
	flush_pending=false
	if online and server and peer:peer.host.flush()

func publish(packet,important):
	packet.protocol=PROTOCOL
	if matchmaking:packet.queue_mode=packet.r[0]
	var data=var_to_bytes(packet).compress(FileAccess.COMPRESSION_DEFLATE)
	if important:
		if matchmaking:
			for id in packet.p:
				if id>0:transition.rpc_id(id,data)
		else:transition.rpc(data)
		return
	var n=ceili(data.size()/1120.0)
	for i in n:
		var part=data.slice(1120*i,1120*(i+1))
		if matchmaking:
			for id in packet.p:
				if id>0:state.rpc_id(id,packet.t,i,n,part)
		else:state.rpc(packet.t,i,n,part)

@rpc("authority","call_remote","unreliable",2)
func state(stamp:int,i:int,n:int,data:PackedByteArray):
	if n<1 or n>240 or i<0 or i>=n or data.size()>1120:return
	if !chunks.has(stamp):
		for k in chunks.keys():
			if k<stamp-9:chunks.erase(k)
		chunks[stamp]={}
	chunks[stamp][i]=data
	if chunks[stamp].size()!=n:return
	var all_bytes=PackedByteArray()
	for j in n:
		if !chunks[stamp].has(j):return
		all_bytes.append_array(chunks[stamp][j])
	chunks.erase(stamp)
	snapshot(all_bytes)

@rpc("authority","call_remote","reliable")
func notice(data:Array):
	if data[0]=="removed":fail(data[1] if data.size()>1 else "Ведущий исключил вас из матча")
	elif data[0]=="queue":
		if match_mode<0 or match_mode!=data[1]:return
		joining=false
		found=data[2]
		needed=data[3]
		busy=data[4]
		fill_at=Time.get_ticks_msec()+data[5] if data.size()>5 else 0
	else:event.emit(data)

# Cosmetic bursts should never hold up damage and elimination confirmations.
@rpc("authority","call_remote","unreliable",2)
func impact_fx(data:Array):
	event.emit(data)

func latency(id):
	if online and id>1 and multiplayer.get_peers().has(id):
		var remote=peer.get_peer(id)
		remote.ping()
		return remote.get_statistic(ENetPacketPeer.PEER_LAST_ROUND_TRIP_TIME)
	return 0

static func valid(c,last,n):
	if typeof(c)!=TYPE_ARRAY or c.size()!=7:
		return false
	for i in [0,4,5,6]:
		if typeof(c[i])!=TYPE_INT:return false
	if typeof(c[1])!=TYPE_VECTOR2 or typeof(c[2])!=TYPE_FLOAT or typeof(c[3])!=TYPE_FLOAT:return false
	return c[0]>last and c[0]-last<600 and c[1].is_finite() and c[1].length_squared()<1.01 and is_finite(c[2]) and absf(c[2])<100 and absf(c[3])<=1.55 and c[4]>=0 and c[4]<4096 and c[5]>=0 and c[5]<n and c[6]>=0 and c[6]<=MAX_COMMAND
