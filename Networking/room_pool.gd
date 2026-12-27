extends "res://Networking/account_rpc.gd"

func _ready():
	super()
	address=OS.get_environment("ACCOUNT_HOST")
	var service=FileAccess.get_file_as_string(OS.get_environment("ACCOUNT_KEY")).strip_edges()
	if service.length()!=64:
		get_tree().quit(1)
		return
	var status=preload("res://Networking/matchmaking.gd").new()
	var workers={}
	while is_inside_tree():
		for port in workers.keys():
			if !OS.is_process_running(workers[port]):workers.erase(port)
		var draining=FileAccess.file_exists(status.DRAIN) and Time.get_unix_time_from_system()-FileAccess.get_modified_time(status.DRAIN)<90
		var reply=await request({"op":"pool","service":service,"ports":workers.keys(),"draining":draining})
		status.marker("/tmp/snowstrike-ready",reply.has("start"))
		if !draining:
			for value in reply.get("start",[]):
				var port=int(value)
				if port<29000 or port>29015 or workers.has(port):continue
				var pid=OS.create_process(OS.get_executable_path(),["--headless","--","--room","--port",str(port)])
				if pid>0:workers[port]=pid
		status.marker(status.FREE,workers.is_empty())
		status.marker(status.IDLE,draining and workers.is_empty())
		await get_tree().create_timer(.8).timeout
