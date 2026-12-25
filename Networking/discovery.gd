extends RefCounted

# Only game servers transmit. A browser listens while the join page is open.
const PORT=28997
const MAGIC=0x53533901
const TTL_MS=5000
const MAX_ROOMS=48
var socket:PacketPeerUDP
var rooms={}
var next_send=0
var local_ip=""
var status=""

static func code(endpoint:String):
	return "#%04d"%(endpoint.hash()%10000)

func close():
	if socket:socket.close()
	socket=null
	rooms.clear()
	local_ip=""
	next_send=0

func advertise(ip:String,port:int):
	close()
	if ip=="":return
	socket=PacketPeerUDP.new()
	if socket.bind(0,ip)!=OK:
		close()
		print("NET Radmin VPN: автопоиск недоступен, используйте адрес сервера.")
		return
	local_ip=ip
	socket.set_broadcast_enabled(true)
	socket.set_dest_address("26.255.255.255",PORT)
	print("Radmin VPN    Сервер ",code(ip+":"+str(port)))

func announce(g):
	var now=Time.get_ticks_msec()
	if local_ip=="" or now<next_send:return
	next_send=now+1000
	var humans=0
	for id in g.players:
		if id>0:humans+=1
	# Fixed-size packet. Never publish player names or machine details.
	var data=PackedByteArray()
	data.resize(9)
	data.encode_u32(0,MAGIC)
	data.encode_u16(4,g.net.port)
	data[6]=g.arena.index
	data[7]=humans
	data[8]=g.capacity
	socket.put_packet(data)

func browse(ip:String):
	close()
	if ip=="":
		status="Адаптер Radmin VPN не найден"
		return
	socket=PacketPeerUDP.new()
	if socket.bind(PORT,"0.0.0.0")!=OK:
		close()
		status="Поиск недоступен    UDP %d занят"%PORT
		return
	status="Ищем серверы в вашей сети…"

func poll():
	if !socket or local_ip!="":return
	var now=Time.get_ticks_msec()
	for key in rooms.keys():
		if rooms[key].expires<=now:rooms.erase(key)
	for i in mini(32,socket.get_available_packet_count()):
		var data=socket.get_packet()
		receive(socket.get_packet_ip(),data,now)

func receive(ip:String,data:PackedByteArray,now:int):
	if !ip.begins_with("26.") or data.size()!=9 or data.decode_u32(0)!=MAGIC:return
	var port=data.decode_u16(4)
	if !port or data[6]>4 or data[8]==0 or data[7]>data[8]:return
	# Use the actual sender, never an address supplied in the payload.
	var key=ip+":"+str(port)
	if !rooms.has(key) and rooms.size()>=MAX_ROOMS:return
	rooms[key]={"ip":ip,"port":port,"map":data[6],"people":data[7],"capacity":data[8],"expires":now+TTL_MS}
