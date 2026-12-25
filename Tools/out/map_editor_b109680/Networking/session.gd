extends Node
signal lost(reason)
signal request_join(id,nick,team)
signal left(id)
signal synced(packet)
signal event(data)
signal input_received(id,commands)
var peer:ENetMultiplayerPeer
var server=true
var online=false
var local=1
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
var restricted=false

func _exit_tree():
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
	multiplayer.connected_to_server.connect(func():
		if !joining:return
		local=multiplayer.get_unique_id()
		stage="Вход в матч"
		print("NET connected, registering")
		register.rpc_id(1,nick,team))
	multiplayer.server_disconnected.connect(func():fail("Связь с сервером потеряна"))
	multiplayer.connection_failed.connect(func():fail("Нет ответа. Проверьте адрес и UDP-порт хоста"))
	multiplayer.peer_disconnected.connect(func(id):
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
	peer=ENetMultiplayerPeer.new()
	peer.set_bind_ip(bind_ip)
	var err=peer.create_server(port,slots if dedicated else slots-1)
	if err!=OK and auto_port and !dedicated:
		peer=ENetMultiplayerPeer.new()
		peer.set_bind_ip(bind_ip)
		err=peer.create_server(0,slots-1)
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
	internet.stop()
	restricted=false
	online=false
	joining=false
	clear_lookup()
	stage=""
	addresses.clear()
	chunks.clear()
	if peer:
		multiplayer.multiplayer_peer=OfflineMultiplayerPeer.new()
		peer.close()
	peer=null
	server=true
	local=1

@rpc("any_peer","call_remote","reliable")
func register(n:String,t:int):
	if server:
		request_join.emit(multiplayer.get_remote_sender_id(),n.left(16).strip_edges(),clampi(t,-1,1))

@rpc("any_peer","call_remote","unreliable_ordered",1)
func submit(commands:Array):
	if server and commands.size()<=4:
		input_received.emit(multiplayer.get_remote_sender_id(),commands)

var chunks={}
@rpc("authority","call_remote","reliable",3)
func transition(data:PackedByteArray):
	snapshot(data)

func snapshot(data):
	if !online or server or local==0:return
	var packet=bytes_to_var(data.decompress_dynamic(262144,FileAccess.COMPRESSION_DEFLATE))
	if !(packet is Dictionary) or !(packet.get("p") is Dictionary) or !packet.p.has(local):return
	joining=false
	synced.emit(packet)

func publish(packet,important):
	var data=var_to_bytes(packet).compress(FileAccess.COMPRESSION_DEFLATE)
	if important:
		transition.rpc(data)
		return
	var n=ceili(data.size()/1120.0)
	for i in n:
		state.rpc(packet.t,i,n,data.slice(1120*i,1120*(i+1)))

@rpc("authority","call_remote","unreliable",2)
func state(stamp:int,i:int,n:int,data:PackedByteArray):
	if n<1 or n>240 or i<0 or i>=n or data.size()>1120:return
	for k in chunks.keys():
		if k<stamp-9:chunks.erase(k)
	if !chunks.has(stamp):chunks[stamp]={}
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
	event.emit(data)

func latency(id):
	if online and id>1 and multiplayer.get_peers().has(id):
		return peer.get_peer(id).get_statistic(ENetPacketPeer.PEER_ROUND_TRIP_TIME)
	return 0

static func valid(c,last,n):
	if typeof(c)!=TYPE_ARRAY or c.size()!=7:
		return false
	for i in [0,4,5,6]:
		if typeof(c[i])!=TYPE_INT:return false
	if typeof(c[1])!=TYPE_VECTOR2 or typeof(c[2])!=TYPE_FLOAT or typeof(c[3])!=TYPE_FLOAT:return false
	return c[0]>last and c[0]-last<600 and c[1].is_finite() and c[1].length_squared()<1.01 and is_finite(c[2]) and absf(c[2])<100 and absf(c[3])<=1.55 and c[4]>=0 and c[4]<512 and c[5]>=0 and c[5]<n and c[6]>=0 and c[6]<=8
