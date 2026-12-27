extends RefCounted

# In-memory view of the account. Local transactions are used by isolated tests.
var remote=false
const C=preload("res://Inventory/catalog.gd")
const FILE="user://career.cfg"
const PRICE={0:30,1:60,2:90,3:105,4:120,5:135,6:150,8:180,C.GUIDED:0}
# Keep saved and wire IDs stable. Slot 2 is the separate healing action.
const SPECIAL=[1,3,4,C.BOUNCE,C.STONE,C.TRANSFER,C.GRENADE,C.SMOKE,C.FRAG]
const COST=[0,3,0,6,9,8,6,12,10,5,10]
const SUPPLY=[0,16,0,16,12,3,12,2,4,4,2]
const CASE_WEAPON=3
const CASE_RECIPE=7
const CASE_FAHRENHEIT=25
var case_rng=RandomNumberGenerator.new()
const JOBS=[
	["Завершить матч",1,15,1,0],
	["Выиграть матч",1,15,2,0],
	["Устранить 15 соперников",15,15,2,3],
	["Завершить 7 матчей",7,60,4,4],
	["Выиграть 4 матча",4,60,5,0],
	["Устранить 50 соперников",50,60,5,5],
]
var fahrenheit=0
var ice=0
var cases=0
var weapons=[C.GUIDED]
var crafted=[]
var recipes=[1]
var guns=[]
var gadget=-1
var kinds=[]
var day=-1
var week=-1
var progress=[0,0,0,0,0,0]
var path=""
var save_error=false
var last_reward=""
var reward_bonus=0

static func ids(raw,limit,low,high):
	var result=[]
	if raw is Array:
		for id in raw:
			if id is int and id>=low and id<=high and id not in result:
				result.append(id)
				if result.size()>=limit:break
	return result

static func snow_ids(raw):
	return ids(raw,C.FRAG,1,C.FRAG).filter(func(k):return k in SPECIAL)

static func weapon_ids(raw,limit):
	if !(raw is Array):return []
	return ids(raw.filter(func(id):return id is int and PRICE.has(id)),limit,0,C.GUIDED)

func open(file=FILE):
	path=file
	var cfg=ConfigFile.new()
	if file!="" and cfg.load(file)==OK:
		for key in ["fahrenheit","ice","cases","day","week"]:
			var n=cfg.get_value("profile",key,get(key))
			if n is int:set(key,maxi(0,n))
		weapons=weapon_ids(cfg.get_value("profile","weapons",[]),PRICE.size())
		recipes=snow_ids(cfg.get_value("profile","recipes",[]))
		if 1 not in recipes:recipes.append(1)
		crafted=snow_ids(cfg.get_value("profile","crafted",[]))
		guns=C.loadout(weapon_ids(cfg.get_value("profile","guns",[]),PRICE.size()).filter(func(i):return i in weapons))
		gadget=cfg.get_value("profile","gadget",-1)
		if C.GUIDED not in weapons:weapons.append(C.GUIDED)
		if gadget==C.GUIDED and C.at_slot(guns,3)==-1:guns.append(C.GUIDED)
		if gadget not in C.GADGETS:gadget=-1
		kinds=snow_ids(cfg.get_value("profile","kinds",[])).filter(func(i):return i in crafted).slice(0,C.WHEEL_SIZE-1)
		var values=cfg.get_value("profile","progress",[])
		if values is Array:
			for i in mini(progress.size(),values.size()):
				if values[i] is int:progress[i]=clampi(values[i],0,JOBS[i][1])
	refresh()

func save():
	if path=="":return
	var cfg=ConfigFile.new()
	for key in ["fahrenheit","ice","cases","weapons","recipes","crafted","guns","gadget","kinds","progress","day","week"]:
		cfg.set_value("profile",key,get(key))
	save_error=cfg.save(path+".tmp")!=OK or DirAccess.rename_absolute(path+".tmp",path)!=OK
	if save_error:push_error("Не удалось сохранить профиль")

func refresh(today=-1):
	if remote:return
	if today<0:
		today=floori(Time.get_unix_time_from_datetime_dict(Time.get_date_dict_from_system())/86400.0)
	var monday=floori((today+3)/7.0)
	if today==day and monday==week:return
	if today!=day:
		day=today
		for i in 3:progress[i]=0
	if monday!=week:
		week=monday
		for i in range(3,6):progress[i]=0
	save()

func finish(kills,won):
	refresh()
	cases+=1
	var before=fahrenheit
	var gains=[1,int(won),maxi(0,kills)]
	for i in JOBS.size():
		var job=JOBS[i]
		if progress[i]>=job[1]:continue
		progress[i]=mini(job[1],progress[i]+gains[i%3])
		if progress[i]==job[1]:
			fahrenheit+=job[2]
			ice+=job[3]
			if job[4]>0 and job[4] not in recipes:recipes.append(job[4])
	record_reward(before)
	save()

func record_reward(before):
	last_reward="+1 кейс"
	reward_bonus=maxi(0,fahrenheit-before)

const GRANT_LIMIT=999999

# Only the local host panel calls these methods. No wallet data travels over ENet.
func grant(resource:String,amount:int):
	if resource not in ["fahrenheit","ice","cases"] or amount<1 or amount>GRANT_LIMIT:return false
	var current=get(resource)
	if current>9223372036854775807-amount:return false
	set(resource,current+amount)
	save()
	if save_error:set(resource,current)
	return !save_error

func all_unlocked():
	return weapons.size()==PRICE.size() and crafted.size()==SPECIAL.size() and recipes.size()==SPECIAL.size()

func unlock_all():
	if all_unlocked():return true
	var previous=[weapons,recipes,crafted]
	weapons=PRICE.keys()
	recipes=SPECIAL.duplicate()
	crafted=recipes.duplicate()
	save()
	if save_error:
		weapons=previous[0]
		recipes=previous[1]
		crafted=previous[2]
	return !save_error

func admin_unlock_weapon(id:int):
	if !PRICE.has(id):return false
	var previous_weapons=weapons.duplicate()
	var previous_guns=guns.duplicate()
	if id not in weapons:weapons.append(id)
	var number=C.slot_for(id)
	var equipped=C.at_slot(guns,number)
	if equipped!=-1:guns.erase(equipped)
	if id not in guns:guns.append(id)
	guns=C.loadout(guns)
	save()
	if save_error:
		weapons=previous_weapons
		guns=previous_guns
	return !save_error

func admin_unlock_snow(id:int):
	if id not in SPECIAL:return false
	var previous=[recipes.duplicate(),crafted.duplicate(),kinds.duplicate()]
	if id not in recipes:recipes.append(id)
	if id not in crafted:crafted.append(id)
	if id not in kinds and kinds.size()<C.WHEEL_SIZE-1:kinds.append(id)
	save()
	if save_error:
		recipes=previous[0]
		crafted=previous[1]
		kinds=previous[2]
	return !save_error

func admin_equip_gadget(id:int):
	if id not in C.GADGETS:return false
	var previous_gadget=gadget
	var previous_guns=guns.duplicate()
	gadget=id
	var equipped=C.at_slot(guns,5)
	if equipped!=-1:guns.erase(equipped)
	if id not in guns:guns.append(id)
	guns=C.loadout(guns)
	save()
	if save_error:
		gadget=previous_gadget
		guns=previous_guns
	return !save_error

func case_pool():
	var guns_left=PRICE.keys().filter(func(id):return id not in weapons)
	var recipes_left=SPECIAL.filter(func(k):return k not in recipes and k not in crafted)
	var w=0 if guns_left.is_empty() else CASE_WEAPON
	var r=0 if recipes_left.is_empty() else CASE_RECIPE
	return {"weapons":guns_left,"recipes":recipes_left,"odds":[w,r,CASE_FAHRENHEIT,100-w-r-CASE_FAHRENHEIT]}

# Visual cards use a different generator, so skipping a spin never alters the next drop.
static func draw_prize(pool,rng):
	var roll=rng.randi_range(0,99)
	if roll<pool.odds[0]:return ["weapon",pool.weapons[rng.randi_range(0,pool.weapons.size()-1)]]
	roll-=pool.odds[0]
	if roll<pool.odds[1]:return ["recipe",pool.recipes[rng.randi_range(0,pool.recipes.size()-1)]]
	if roll<pool.odds[1]+pool.odds[2]:return ["fahrenheit",rng.randi_range(5,15)]
	return ["ice",rng.randi_range(3,6)]

func open_case():
	if cases<1:return []
	var prize=draw_prize(case_pool(),case_rng)
	var amount=prize[1]
	cases-=1
	match prize[0]:
		"weapon":weapons.append(amount)
		"recipe":recipes.append(amount)
		"fahrenheit":fahrenheit+=amount
		"ice":ice+=amount
	save()
	if save_error:
		cases+=1
		match prize[0]:
			"weapon":weapons.erase(amount)
			"recipe":recipes.erase(amount)
			"fahrenheit":fahrenheit-=amount
			"ice":ice-=amount
		return []
	return prize

func buy(id):
	if id not in PRICE or id in weapons or fahrenheit<PRICE[id]:return false
	fahrenheit-=PRICE[id]
	weapons.append(id)
	save()
	return true

func craft(k):
	if k not in SPECIAL or k not in recipes or k in crafted or ice<COST[k]:return false
	ice-=COST[k]
	crafted.append(k)
	save()
	return true

func toggle_weapon(id):
	if id not in weapons:return false
	var previous=C.at_slot(guns,C.slot_for(id))
	guns.erase(previous)
	if id!=previous:guns.append(id)
	save()
	return true

func toggle_gadget(id=C.ROCKET):
	if id in C.GADGETS:gadget=-1 if gadget==id else id
	save()

func toggle_snow(k):
	if k not in SPECIAL or k not in crafted:return false
	if k in kinds:kinds.erase(k)
	elif kinds.size()<C.WHEEL_SIZE-1:kinds.append(k)
	else:return false
	save()
	return true

func move_snow(k,step):
	var i=kinds.find(k)
	if i<0 or kinds.size()<2:return
	var target=posmod(i+step,kinds.size())
	kinds[i]=kinds[target]
	kinds[target]=k
	save()

func kit():
	return [guns+([gadget] if gadget in C.GADGETS else []),snow_ids(kinds).slice(0,C.WHEEL_SIZE-1)]
