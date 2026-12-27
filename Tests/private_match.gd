extends "res://Tests/matchmaking.gd"

class RoomService:
	func request(data):
		if data.op=="room_status":return {"ok":true}
		var host=data.token=="a".repeat(64)
		return {"uid":1 if host else 2,"name":"Хост" if host else "Гость","kit":[[],[]],
			"code":"abc123","team":int(host),"config":[1,2,2,2] if host else []}

func run():
	server=game()
	server.dedicated=true
	server.queue_service=server.Matchmaking.new()
	server.queue_service.rpc=RoomService.new()
	server.queue_service.room_port=29000
	server.net.matchmaking=true
	server.host(32786,true)
	var owner=game()
	owner.connect_server("127.0.0.1",32786)
	owner.net.ticket="a".repeat(64)
	for i in 150:
		await process_frame
		if owner.can_start():break
	check(owner.can_start() and owner.arena.index==2 and owner.rules.mode==1,"host settings")
	var guest=game()
	guest.connect_server("127.0.0.1",32786)
	guest.net.ticket="b".repeat(64)
	for i in 150:
		await process_frame
		if guest.phase=="lobby":break
	check(guest.phase=="lobby" and !guest.can_start(),"guest joined")
	owner.request_start()
	for i in 150:
		await process_frame
		if guest.phase=="play":break
	check(guest.phase=="play" and guest.players.size()==4 and server.difficulty==2,"host starts with bots")
	check(guest.players.get(owner.net.local) and guest.players[owner.net.local].team==1 and guest.players[guest.net.local].team==0,"chosen colors")
	owner.leave()
	for i in 150:
		await process_frame
		if guest.phase=="menu":break
	check(guest.phase=="menu" and server.players.is_empty() and server.queue_service.room_code=="","host closes room")
	server.leave()
	quit(failures)
