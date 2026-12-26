extends RefCounted

const Session=preload("res://Networking/session.gd")
const Matchmaking=preload("res://Networking/matchmaking.gd")
const TIMEOUT_MS=3000
const RETRY_MS=10000
var available=false
var checked=false
var next_check=0
var deadline=0
var lookup=IP.RESOLVER_INVALID_ID
var port=0
var peer:ENetMultiplayerPeer

func close():
	if lookup!=IP.RESOLVER_INVALID_ID:
		IP.erase_resolve_item(lookup)
		lookup=IP.RESOLVER_INVALID_ID
	if peer:
		peer.close()
		peer=null
	deadline=0
	next_check=0
	available=false
	checked=false

func finish(ok,now):
	close()
	available=ok
	checked=true
	next_check=now+RETRY_MS

func connect_probe(ip,now):
	peer=ENetMultiplayerPeer.new()
	if !ip.is_valid_ip_address() or peer.create_client(ip,port)!=OK:
		finish(false,now)

func poll(target,now=Time.get_ticks_msec()):
	if now<next_check:return
	if deadline==0:
		var address=Session.Address.parse(target,str(Matchmaking.PORT))
		if address.is_empty():
			finish(false,now)
			return
		deadline=now+TIMEOUT_MS
		port=address.port
		if address.ip.is_valid_ip_address():connect_probe(address.ip,now)
		else:
			lookup=IP.resolve_hostname_queue_item(address.ip)
			if lookup==IP.RESOLVER_INVALID_ID:finish(false,now)
	elif now>=deadline:finish(false,now)
	elif lookup!=IP.RESOLVER_INVALID_ID:
		var status=IP.get_resolve_item_status(lookup)
		if status==IP.RESOLVER_STATUS_WAITING:return
		var ip=IP.get_resolve_item_address(lookup) if status==IP.RESOLVER_STATUS_DONE else ""
		IP.erase_resolve_item(lookup)
		lookup=IP.RESOLVER_INVALID_ID
		connect_probe(ip,now)
	elif peer:
		peer.poll()
		if peer.get_connection_status()==MultiplayerPeer.CONNECTION_DISCONNECTED:
			finish(false,now)
		elif peer.get_available_packet_count()>0:
			# Inspect only the greeting. Never dispatch RPCs from a status probe.
			# SceneMultiplayer.send_bytes prepends a one-byte command.
			var hello=peer.get_packet_peer()==1 and peer.get_packet_channel()==Session.STATUS_CHANNEL
			finish(hello and peer.get_packet().slice(1)==Session.match_hello(),now)
