extends SceneTree
const Address=preload("res://Networking/address.gd")
const Internet=preload("res://Networking/internet.gd")
var failures=0

class FakeRouter:
	var ip="203.0.113.17"
	var added=[]
	var removed=[]
	var response=UPNP.UPNP_RESULT_SUCCESS
	func discover(_timeout,_ttl):return UPNP.UPNP_RESULT_SUCCESS
	func get_gateway():return self
	func is_valid_gateway():return true
	func query_external_address():return ip
	func add_port_mapping(outside,inside,_title,proto,duration):
		added.append([outside,inside,proto,duration])
		return response
	func delete_port_mapping(outside,proto):
		removed.append([outside,proto])
		return UPNP.UPNP_RESULT_SUCCESS

func check(ok,label):
	if !ok:failures+=1
	print("PASS " if ok else "FAIL ",label)

func _initialize():
	run.call_deferred()

func settle(web):
	for i in 200:
		await process_frame
		web.poll()
		if !web.worker.is_started():return
	check(false,"UPnP thread finished")

func run():
	var directory=preload("res://Networking/discovery.gd").new()
	var beacon=PackedByteArray([0,0,0,0,0,0,4,0,10])
	beacon.encode_u32(0,directory.MAGIC)
	beacon.encode_u16(4,29001)
	directory.receive("192.168.1.1",beacon,10)
	directory.receive("26.1.2.3",beacon.slice(0,7),10)
	check(directory.rooms.is_empty(),"ignore unrelated broadcasts")
	directory.receive("26.1.2.3",beacon,10)
	beacon[7]=3
	directory.receive("26.1.2.3",beacon,20)
	beacon.encode_u16(4,29002)
	directory.receive("26.1.2.3",beacon,20)
	check(directory.rooms.size()==2 and directory.rooms["26.1.2.3:29001"].people==3,"refresh one server and distinguish ports")
	directory.close()
	check(directory.rooms.is_empty(),"clear discovered servers on exit")
	check(Address.parse(" 26.1.2.3:32781 ","28998")=={"ip":"26.1.2.3","port":32781},"paste IPv4 and port")
	check(Address.parse("[::1]:28998","")=={"ip":"::1","port":28998},"IPv6 invitation")
	check(Address.parse("game.example","123").ip=="game.example","hostnames")
	for ip in ["","0.0.0.0","999.1.1.1","127.0.0.1:0","127.0.0.1:65536","1.2.3.4:","http://localhost","foo bar"]:
		check(Address.parse(ip,"28998").is_empty(),"bad endpoint "+ip)
	var router=FakeRouter.new()
	var web=Internet.new()
	web.start(32781,router)
	await settle(web)
	check(web.active and web.endpoint.begins_with(router.ip+":"),"temporary endpoint")
	if web.active:
		var ext=int(web.endpoint.get_slice(":",1))
		check(router.added==[[ext,32781,"UDP",3600]],"bounded UDP lease")
		web.stop()
		await settle(web)
		check(router.removed==[[ext,"UDP"]],"revoke on exit")
	web.start(32781,router)
	web.stop()
	await settle(web)
	check(!web.active and router.removed.size()==2,"cancel in flight")
	router.ip="100.64.1.2"
	web.start(32781,router)
	await settle(web)
	check(!web.active and web.error!="" and router.added.size()==2,"CGNAT blocked")
	router.ip="203.0.113.17"
	router.response=UPNP.UPNP_RESULT_ONLY_PERMANENT_LEASE_SUPPORTED
	web.start(32781,router)
	await settle(web)
	web.finish()
	check(!web.active and router.removed.size()==2 and router.added.size()==3,"no permanent fallback or delete on refusal")
	var g=preload("res://MatchManager/match.gd").new()
	root.add_child(g)
	var silent=PacketPeerUDP.new()
	check(silent.bind(0,"127.0.0.1")==OK,"fixture socket")
	var port=silent.get_local_port()
	g.connect_server("localhost",port)
	g.leave()
	await process_frame
	check(!g.net.online and g.net.lookup==IP.RESOLVER_INVALID_ID,"cancel resolver")
	g.connect_server("127.0.0.1",port)
	await process_frame
	check(g.phase=="joining" and g.net.joining,"connecting")
	g.net.deadline=Time.get_ticks_msec()
	await process_frame
	await process_frame
	check(g.phase=="menu" and !g.net.online and g.msg.contains("10"),"timeout and release")
	silent.close()
	var dummy=ENetMultiplayerPeer.new()
	check(dummy.create_server(0,2)==OK,"silent ENet server")
	g.connect_server("127.0.0.1",dummy.host.get_local_port())
	for i in 180:
		dummy.poll()
		await process_frame
		if g.net.local!=0:break
	check(g.net.local>1 and g.net.joining,"transport connected, registration pending")
	g.net.snapshot(var_to_bytes({"p":{1:{}}}).compress(FileAccess.COMPRESSION_DEFLATE))
	check(g.net.joining and g.incoming.is_empty(),"ignore snapshot without self")
	g.net.deadline=Time.get_ticks_msec()
	await process_frame
	await process_frame
	check(g.phase=="menu" and g.msg.contains("версии"),"registration timeout")
	dummy.close()
	g.connect_server("127.0.0.1",port)
	g.net.fail("old failure")
	g.leave()
	g.host(port,true)
	await process_frame
	check(g.phase=="lobby" and g.net.online,"late failure cannot close restarted host")
	g.leave()
	g.queue_free()
	await process_frame
	quit(failures)
