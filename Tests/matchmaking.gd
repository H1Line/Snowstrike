extends SceneTree

const Game=preload("res://MatchManager/match.gd")
const Status=preload("res://Networking/match_status.gd")
var failures=0
var status=Status.new()
var server
var port
var target
var mode=5 if OS.get_cmdline_user_args().has("--mega") else 0

func _initialize():run.call_deferred()

func check(ok,label):
	if !ok:failures+=1
	print("PASS " if ok else "FAIL ",label)

func game():
	var g=Game.new()
	g.name="Instance"+str(root.get_child_count())
	var viewport=SubViewport.new()
	viewport.own_world_3d=true
	root.add_child(viewport)
	set_multiplayer(SceneMultiplayer.new(),NodePath(str(viewport.get_path())+"/"+g.name))
	viewport.add_child(g)
	return g

func probe():
	var now=status.next_check
	for i in 200:
		status.poll(target,now+i)
		if !status.deadline:return
		await process_frame
	status.poll(target,now+status.TIMEOUT_MS)

func run():
	server=game()
	server.dedicated=true
	var socket=PacketPeerUDP.new()
	socket.bind(0,"127.0.0.1")
	port=socket.get_local_port()
	target="127.0.0.1:"+str(port)
	await probe()
	check(status.checked and !status.available,"silent UDP endpoint")
	socket.close()
	server.host(port,true)
	await probe()
	check(!status.available and server.players.is_empty(),"private ENet lobby is not a queue")
	server.leave()
	server.queue_service=server.Matchmaking.new()
	server.net.matchmaking=true
	server.host(port,true)
	await probe()
	check(status.available and server.queue_service.waiting.is_empty() and server.players.is_empty(),"automatic recovery without registration")
	server.leave()
	await probe()
	check(!status.available,"disable after shutdown")
	server.host(port,true)
	await probe()
	check(status.available,"enable after restart")
	var clients=[]
	var seats=server.seats(mode)
	for i in seats+1:
		var client=game()
		clients.append(client)
		client.connect_server("127.0.0.1",port,2 if i==0 else mode)
	for i in 300:
		await process_frame
		if clients[0].net.found==1 and clients.slice(1).all(func(c):return c.phase=="play"):break
	check(clients.slice(1).all(func(c):return c.phase=="play" and c.rules.mode==mode),"all clients joined the chosen mode")
	check(server.phase=="play" and server.players.size()==seats and server.leader==0,"full roster autostarts without leader")
	check(clients[1].phase=="play" and clients[1].players.size()==seats,"client receives the correct match")
	check(clients[0].net.found==1 and clients[0].players.is_empty() and clients[0].phase=="joining","other mode stays queued")
	clients[0].leave()
	for i in 100:
		await process_frame
		if server.queue_service.waiting.is_empty():break
	check(server.queue_service.waiting.is_empty(),"cancel removes queue entry")
	# Start a second instance of the same mode without advancing wall time.
	var extra=game()
	clients.append(extra)
	extra.connect_server("127.0.0.1",port,mode)
	for i in 200:
		await process_frame
		if extra.net.found==1:break
	var queue=server.queue_service
	var peer=extra.net.local
	if !queue.waiting.has(peer):
		check(false,"second match can queue")
		quit(failures)
		return
	var deadline=queue.waiting[peer][3]+queue.WAIT_MS
	queue.update(server,deadline-1)
	check(queue.waiting.has(peer) and extra.net.fill_at>0,"countdown before bot fill")
	queue.update(server,deadline)
	for i in 200:
		await process_frame
		if extra.phase=="play":break
	var room=queue.assigned.get(peer)
	check(room!=null and room!=server and room.players.size()==seats and extra.players.size()==seats and room.players.has(-1),"bot fill at 30 seconds")
	check(room!=null and room.get_world_3d()!=server.get_world_3d() and room.players[peer].targets().size()==seats and !clients[1].players.has(peer),"separate worlds and rosters")
	extra.leave()
	for i in 100:
		await process_frame
		if !is_instance_valid(room):break
	check(!is_instance_valid(room) and !queue.assigned.has(peer) and server.players.size()==seats,"empty room freed independently")
	server.rules.winner=0
	await physics_frame
	await physics_frame
	server.remaining=0
	for i in 300:
		await process_frame
		if clients[1].phase=="menu":break
	check(server.phase=="lobby" and server.players.is_empty() and clients[1].phase=="menu","finish returns clients to menu and frees server")
	# Let delayed disconnects complete before the tree is destroyed.
	await create_timer(.8).timeout
	for client in clients:client.leave()
	server.leave()
	status.close()
	quit(failures)
