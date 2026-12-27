extends Control

const Versions=preload("res://versions.gd")
const SOURCES=["https://github.com/H1Line/Snowstrike/releases/","https://31.76.27.247:8443/releases/"]
const NEXT="res://Launcher/launch.tscn"
const CACHE="user://updates/"
const BLUE=Color("508aff")
const PIXEL=preload("res://PixelifySans.ttf")
const WHITE=Color("f6f9ff")
var status="Проверка обновлений"
var failure=""
var progress=0.
var request:HTTPRequest
var total=0
var asset=""
var cache=""
var bundled={}
var skip=false
var waiting=false
var loading=false
var smoke=false

# Same seven-row lettering as UI/interface.gd, available before Game.pck mounts.
const GLYPHS={
	"S":[30,49,48,30,3,35,30],"N":[51,59,59,63,55,55,51],
	"O":[30,51,51,51,51,51,30],"W":[99,99,107,107,127,119,99],
	"T":[63,63,12,12,12,12,12],"R":[62,51,51,62,54,51,51],
	"I":[30,30,12,12,12,30,30],"K":[51,54,60,56,60,54,51],
	"E":[63,48,48,62,48,48,63]
}

func stamp(word,x,y,unit):
	for ch in word:
		var width=7 if ch=="W" else 6
		for row in 7:
			for col in width:
				if GLYPHS[ch][row] & (1<<(width-1-col)):
					var pixel=Rect2(x+col*unit,y+row*unit,unit,unit)
					draw_rect(Rect2(pixel.position+Vector2(0,unit),pixel.size),Color("2858b8"))
					draw_rect(pixel,WHITE.lerp(BLUE,row*.065))
		x+=(width+1)*unit

func _draw():
	stamp("SNOW",32,112,5)
	# Snowball and its trail share the lettering grid.
	for i in 3:
		draw_rect(Rect2(182-i%2*10,117+i*10,30,5),Color("ffd582"))
	for row in 7:
		var inset=[2,1,0,0,0,1,2][row]
		draw_rect(Rect2(202+inset*5,112+row*5,35-inset*10,5),WHITE if row<5 else BLUE)
	stamp("STRIKE",32,158,5)
	if loading or (waiting and total>0):
		draw_string(PIXEL,Vector2(32,250),status,HORIZONTAL_ALIGNMENT_LEFT,155,16,BLUE)
		draw_string(PIXEL,Vector2(178,250),"%d%%"%roundi(progress*100),HORIZONTAL_ALIGNMENT_RIGHT,59,16,WHITE)
		draw_rect(Rect2(32,271,205,5),Color("142450"))
		draw_rect(Rect2(32,271,round(205*progress),5),BLUE)
	else:draw_multiline_string(PIXEL,Vector2(10,250),status,HORIZONTAL_ALIGNMENT_CENTER,250,16,-1,BLUE)

func _process(_dt):
	if waiting and total>0 and request:
		var count=request.get_downloaded_bytes()
		progress=clampf(float(count)/total,0.,1.)
		status="Загрузка"
		queue_redraw()

func _input(event):
	if event is InputEventMouseButton and event.pressed and event.button_index==MOUSE_BUTTON_LEFT:
		get_window().start_drag()
	if waiting and event is InputEventKey and event.pressed and event.keycode==KEY_ESCAPE:
		skip=true
		request.cancel_request()
		request.request_completed.emit(HTTPRequest.RESULT_REQUEST_FAILED,0,PackedStringArray(),PackedByteArray())

func message(title):
	status=title
	queue_redraw()

func report(reason):
	var file=FileAccess.open(CACHE+"last-error.txt",FileAccess.WRITE)
	if file:
		file.store_line(Time.get_datetime_string_from_system()+" "+(asset if total>0 else "Snowstrike-update.json")+" "+reason)
		file.close()
	message(reason+"\nЗапуск локальной версии")
	await get_tree().create_timer(3.).timeout

static func request_error(result,code):
	if code==404:return "Файл не найден (404)"
	if code>=400:
		return "HTTP %d"%code
	elif result==HTTPRequest.RESULT_TIMEOUT:
		return "Сервер не ответил вовремя"
	elif result in [HTTPRequest.RESULT_DOWNLOAD_FILE_CANT_OPEN,HTTPRequest.RESULT_DOWNLOAD_FILE_WRITE_ERROR]:
		return "Не удалось записать файл"
	elif result!=HTTPRequest.RESULT_SUCCESS:
		return "Ошибка связи (%d)"%result
	if code!=200:return "HTTP %d"%code
	return ""

func fetch(url,path="",size=0):
	failure=""
	total=size
	progress=0.
	request=HTTPRequest.new()
	add_child(request)
	request.timeout=6. if path=="" else 180.
	request.body_size_limit=65536 if path=="" else size
	request.accept_gzip=false
	request.download_file=path
	request.use_threads=true
	var error=request.request(url)
	if error!=OK:
		failure=error_string(error)
		request.queue_free()
		return null
	waiting=true
	queue_redraw()
	var reply=await request.request_completed
	waiting=false
	request.queue_free()
	request=null
	if skip:return null
	failure=request_error(reply[0],reply[1])
	if failure!="":return null
	if path!="":return true
	return JSON.parse_string(reply[3].get_string_from_utf8())

func valid(path,item):
	var file=FileAccess.open(path,FileAccess.READ)
	if !file or file.get_length()!=item.size:return false
	file.close()
	message("Проверка файлов игры")
	var digest=[""]
	var task=WorkerThreadPool.add_task(func():digest[0]=FileAccess.get_sha256(path))
	while !WorkerThreadPool.is_task_completed(task):
		await get_tree().process_frame
	WorkerThreadPool.wait_for_task_completion(task)
	return digest[0]==item.sha256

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
		if await valid(item.path,item):best=item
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
	var manifest
	var item={}
	var sources=SOURCES.duplicate()
	for source in SOURCES:
		manifest=await fetch(source+"latest/download/Snowstrike-update.json")
		if skip:return {}
		item=Versions.entry(manifest,asset)
		if !item.is_empty():
			if source!=sources[0]:sources.reverse()
			break
	if item.is_empty():
		await report(failure if failure!="" else "Неверные данные обновления")
		return {}
	if !Versions.newer(item.version,current.version):return {}
	if manifest.get("runtime")!=bundled.runtime:
		OS.alert("Доступна новая версия движка. Установите её из GitHub Releases.","Snowstrike")
		return {}
	message("Загрузка обновления")
	var path=cache+item.version+".pck"
	var temp=path+"."+str(OS.get_process_id())+".part"
	if !(await valid(path,item)):
		for source in sources:
			var ok=await fetch(source+"download/"+item.version+"/"+asset,temp,item.size)
			if ok and await valid(temp,item):
				if DirAccess.rename_absolute(temp,path)!=OK:failure="Не удалось сохранить файл"
				break
			if ok:failure="Файл обновления повреждён"
			if FileAccess.file_exists(temp):DirAccess.remove_absolute(temp)
			if skip:return {}
		if failure!="":
			if FileAccess.file_exists(temp):DirAccess.remove_absolute(temp)
			await report(failure)
			return {}
	item.path=path
	item.manifest=manifest
	item.previous=current.version
	return item

func start_game(item):
	if !FileAccess.file_exists(item.path):return false
	message("Запускаем игру")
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
	const MAIN="res://main.tscn"
	loading=true
	if ResourceLoader.load_threaded_request(MAIN,"PackedScene")!=OK:
		get_tree().quit(1)
		return
	var amount=[]
	while ResourceLoader.load_threaded_get_status(MAIN,amount)==ResourceLoader.THREAD_LOAD_IN_PROGRESS:
		progress=amount[0] if !amount.is_empty() else 0.
		message("Загрузка игры")
		await get_tree().process_frame
	var scene=ResourceLoader.load_threaded_get(MAIN)
	if !scene:
		get_tree().quit(1)
		return
	loading=false
	if !smoke:
		var window=get_window()
		window.borderless=false
		window.unresizable=false
		window.content_scale_size=Vector2i(1152,648)
		window.content_scale_mode=Window.CONTENT_SCALE_MODE_VIEWPORT
		window.size=Vector2i(1280,720)
		window.move_to_center()
		var icon=load("res://Assets/badge.svg")
		if icon:DisplayServer.set_icon(icon.get_image())
	if get_tree().change_scene_to_packed(scene)!=OK:get_tree().quit(1)

static func launcher_size(available:Vector2i) -> Vector2i:
	var unit=floori(minf(available.y*0.30/4,available.x/3.0))
	return Vector2i(3,4)*unit

func _ready():
	launch.call_deferred()

func launch():
	if DisplayServer.get_name()!="headless":
		var window=get_window()
		var area=DisplayServer.screen_get_usable_rect(window.current_screen)
		window.content_scale_size=Vector2i(270,360)
		window.content_scale_mode=Window.CONTENT_SCALE_MODE_CANVAS_ITEMS
		window.size=launcher_size(area.size)
		window.position=area.position+(area.size-window.size)/2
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
	var tree=get_tree()
	var current
	if tree.has_meta("verified_game"):
		current=tree.get_meta("verified_game")
		tree.remove_meta("verified_game")
	else:
		current=bundled if smoke else await installed()
		# Only hand off to a verified pack that has already started successfully.
		if smoke or current.version!=bundled.version:
			if ProjectSettings.load_resource_pack(current.path) and ResourceLoader.exists(NEXT):
				tree.set_meta("verified_game",current)
				if tree.change_scene_to_file(NEXT)==OK:return
				tree.remove_meta("verified_game")
			if smoke:
				tree.quit(1)
				return
	if smoke:
		var passed=await start_game(bundled)
		get_tree().quit(0 if passed else 1)
		return
	if !writable:
		await report("Нет доступа к папке обновлений")
	elif bundled.version!="v0.0.0":
		var candidate=await update(current)
		if !candidate.is_empty():
			if await start_game(candidate):
				get_tree().quit()
				return
			await report("Новая версия не запустилась")
	if await start_game(current):
		get_tree().quit()
		return
	if current.version!=bundled.version and await start_game(bundled):
		get_tree().quit()
		return
	OS.alert("Не удалось запустить игру. Переустановите Snowstrike из GitHub Releases.","Snowstrike")
	get_tree().quit(1)
