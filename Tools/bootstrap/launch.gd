extends Control

const Versions=preload("res://versions.gd")
const RELEASES="https://github.com/H1Line/Snowstrike/releases/"
const CACHE="user://updates/"
const ICE=Color("76eaff")
const WHITE=Color("f6f9ff")
var status="Проверяем обновления…"
var detail=""
var progress=0.
var request:HTTPRequest
var total=0
var asset=""
var cache=""
var bundled={}
var skip=false
var waiting=false
var smoke=false

func _draw():
	var font=ThemeDB.fallback_font
	draw_rect(Rect2(0,0,560,5),ICE)
	draw_string(font,Vector2(35,62),"SNOWSTRIKE",HORIZONTAL_ALIGNMENT_LEFT,-1,30,WHITE)
	draw_string(font,Vector2(35,109),status,HORIZONTAL_ALIGNMENT_LEFT,-1,20,ICE)
	draw_rect(Rect2(36,134,488,5),Color("294761"))
	draw_rect(Rect2(36,134,488*progress,5),ICE)
	draw_string(font,Vector2(35,179),detail,HORIZONTAL_ALIGNMENT_LEFT,-1,15,WHITE)
	if waiting:draw_string(font,Vector2(35,211),"Esc   Запустить установленную версию",HORIZONTAL_ALIGNMENT_LEFT,-1,14,Color("abc6dd"))

func _process(_dt):
	if waiting and total>0 and request:
		var count=request.get_downloaded_bytes()
		progress=clampf(float(count)/total,0.,1.)
		detail="%.1f из %.1f МБ"%[count/1048576.,total/1048576.]
		queue_redraw()

func _input(event):
	if waiting and event is InputEventKey and event.pressed and event.keycode==KEY_ESCAPE:
		skip=true
		request.cancel_request()
		request.request_completed.emit(HTTPRequest.RESULT_REQUEST_FAILED,0,PackedStringArray(),PackedByteArray())

func message(title,subtitle=""):
	status=title
	detail=subtitle
	queue_redraw()

func fetch(url,path="",size=0):
	total=size
	request=HTTPRequest.new()
	add_child(request)
	request.timeout=6. if path=="" else 180.
	request.body_size_limit=65536 if path=="" else size
	request.accept_gzip=false
	request.download_file=path
	request.use_threads=true
	if request.request(url)!=OK:
		request.queue_free()
		return null
	waiting=true
	queue_redraw()
	var reply=await request.request_completed
	waiting=false
	request.queue_free()
	request=null
	if skip or reply[0]!=HTTPRequest.RESULT_SUCCESS or reply[1]!=200:return null
	if path!="":return true
	return JSON.parse_string(reply[3].get_string_from_utf8())

func valid(path,item):
	var file=FileAccess.open(path,FileAccess.READ)
	if !file or file.get_length()!=item.size:return false
	file.close()
	return FileAccess.get_sha256(path)==item.sha256

func installed():
	var best=bundled
	if bundled.version=="v0.0.0":return best
	var dir=DirAccess.open(cache)
	if !dir:return best
	for name in dir.get_files():
		if !name.ends_with(".json"):continue
		var ver=name.trim_suffix(".json")
		if !Versions.newer(ver,best.version):continue
		var item=Versions.entry(JSON.parse_string(FileAccess.get_file_as_string(cache+name)),asset)
		if item.is_empty() or item.version!=ver:continue
		item.path=cache+ver+".pck"
		if valid(item.path,item):best=item
	return best

func prune(version,previous):
	var dir=DirAccess.open(cache)
	if !dir:return
	for name in dir.get_files():
		if !name.ends_with(".pck"):continue
		var ver=name.trim_suffix(".pck")
		if ver==previous or !Versions.newer(version,ver):continue
		if dir.remove(name)==OK and dir.file_exists(ver+".json"):
			dir.remove(ver+".json")

func update(current):
	var manifest=await fetch(RELEASES+"latest/download/Snowstrike-update.json")
	var item=Versions.entry(manifest,asset)
	if item.is_empty() or !Versions.newer(item.version,current.version):return {}
	if manifest.get("runtime")!=bundled.runtime:
		OS.alert("Доступна новая версия движка. Установите её из GitHub Releases.","Snowstrike")
		return {}
	message("Обновляем игру до "+item.version)
	var path=cache+item.version+".pck"
	var temp=path+"."+str(OS.get_process_id())+".part"
	if !valid(path,item):
		var ok=await fetch(RELEASES+"download/"+item.version+"/"+asset,temp,item.size)
		if !ok or !valid(temp,item) or DirAccess.rename_absolute(temp,path)!=OK:
			if FileAccess.file_exists(temp):DirAccess.remove_absolute(temp)
			if !skip:
				message("Не удалось обновить игру","Запускаем версию "+current.version)
				await get_tree().create_timer(1.3).timeout
			return {}
	item.path=path
	item.manifest=manifest
	item.previous=current.version
	return item

func start_game(item):
	if !FileAccess.file_exists(item.path):return false
	progress=1.
	message("Запускаем игру",item.version)
	var nonce=Crypto.new().generate_random_bytes(12).hex_encode()
	var args=PackedStringArray(["--","--boot-ready",nonce,item.version])
	if smoke:args.insert(0,"--headless")
	args.append_array(OS.get_cmdline_user_args())
	var pid=OS.create_process(OS.get_executable_path(),args)
	if pid<=0:return false
	var marker=CACHE+nonce+".ready"
	var deadline=Time.get_ticks_msec()+45000
	while !FileAccess.file_exists(marker):
		if !OS.is_process_running(pid):return false
		# A slow launch must never start a second game over the first.
		if Time.get_ticks_msec()>=deadline:
			if smoke:return false
			get_tree().quit()
			return true
		await get_tree().create_timer(.15).timeout
	DirAccess.remove_absolute(marker)
	if item.has("manifest"):
		var receipt=cache+item.version+".json"
		var temp=receipt+"."+nonce+".part"
		var file=FileAccess.open(temp,FileAccess.WRITE)
		if file:
			file.store_string(JSON.stringify(item.manifest))
			file.close()
			if DirAccess.rename_absolute(temp,receipt)==OK:
				prune(item.version,item.previous)
	return true

func enter_game(version):
	if Versions.parts(version).is_empty():
		get_tree().quit(1)
		return
	var path=bundled.path if version==bundled.version else cache+version+".pck"
	if !ProjectSettings.load_resource_pack(path):
		get_tree().quit(1)
		return
	if !smoke:
		var window=get_window()
		window.unresizable=false
		window.content_scale_size=Vector2i(1152,648)
		window.content_scale_mode=Window.CONTENT_SCALE_MODE_VIEWPORT
		window.size=Vector2i(1280,720)
		window.move_to_center()
		var icon=load("res://Assets/badge.svg")
		if icon:DisplayServer.set_icon(icon.get_image())
	if get_tree().change_scene_to_file("res://main.tscn")!=OK:get_tree().quit(1)

func _ready():
	if OS.has_feature("editor"):
		message("Загрузчик доступен в клиентской сборке")
		return
	var platform="macOS" if OS.get_name()=="macOS" else "Windows"
	asset="Snowstrike-"+platform+".pck"
	bundled=JSON.parse_string(FileAccess.get_file_as_string("res://bundle.json"))
	var dir=OS.get_executable_path().get_base_dir()
	if platform=="macOS":dir=dir.get_base_dir().path_join("Resources")
	bundled.path=dir.path_join("Game.pck")
	cache=ProjectSettings.globalize_path(CACHE+platform+"/"+bundled.runtime+"/").trim_suffix("/")+"/"
	var writable=DirAccess.make_dir_recursive_absolute(cache)==OK
	var args=OS.get_cmdline_user_args()
	smoke=DisplayServer.get_name()=="headless" and args.has("--boot-test")
	if args.has("--boot-ready"):
		if args.size()<3 or args[0]!="--boot-ready":
			get_tree().quit(1)
			return
		enter_game.call_deferred(args[2])
		return
	if smoke:
		var passed=await start_game(bundled)
		get_tree().quit(0 if passed else 1)
		return
	var current=installed()
	if writable and bundled.version!="v0.0.0":
		var candidate=await update(current)
		if !candidate.is_empty() and await start_game(candidate):
			get_tree().quit()
			return
	if await start_game(current):
		get_tree().quit()
		return
	if current.version!=bundled.version and await start_game(bundled):
		get_tree().quit()
		return
	OS.alert("Не удалось запустить игру. Переустановите Snowstrike из GitHub Releases.","Snowstrike")
	get_tree().quit(1)
