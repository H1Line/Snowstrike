extends RefCounted
const SNIPER=8 # Slot 7 remains the bare hand in saves and network commands.
const GUIDED=9
const ROCKET=10
const TURRET=11
const FORT=12
const ICICLE=13
const SMOKE=5 # Replaces Powder in existing profiles.
const BOUNCE=6
const STONE=7
const TRANSFER=8
const GRENADE=9
const FRAG=10
const SHARD=11 # Internal projectile only.
const GRENADES=[GRENADE,SMOKE,FRAG]
const WHEEL_SIZE=6
const RELOAD=8
const MAX_COMMAND=FRAG+3
const MELEE_RANGE=2.1
const GADGETS=[GUIDED,ROCKET,TURRET,FORT]
const PODS=[TURRET,FORT]
const SPECIAL_AMMO=[ROCKET,TURRET,FORT]
const LIMIT={GUIDED:6,ROCKET:3,TURRET:2,FORT:3}
static func throwable(id):
	return id==7 or id in PODS

const ZOOMS=[2,4,6]
const items=[
	preload("res://Inventory/0.tres"),
	preload("res://Inventory/1.tres"),
	preload("res://Inventory/2.tres"),
	preload("res://Inventory/3.tres"),
	preload("res://Inventory/4.tres"),
	preload("res://Inventory/5.tres"),
	preload("res://Inventory/6.tres"),
	preload("res://Inventory/7.tres"),
	preload("res://Inventory/8.tres"),
	preload("res://Inventory/9.tres"),
	preload("res://Inventory/10.tres"),
	preload("res://Inventory/11.tres"),
	preload("res://Inventory/12.tres"),
	preload("res://Inventory/13.tres"),
]
const names=["Снег","Лёд","Лечение","Жёлтый","Мороз","Дымовая граната","Попрыгунчик","Подозрительный снежок","Трансфер","Обычная граната","Осколочная граната","Осколок"]
const short_names=["Снег","Лёд","Лечение","Жёлтый","Мороз","Дымовая","Попрыгунчик","Подозрительный","Трансфер","Граната","Осколочная","Осколок"]
const colors=["fffaff","94ceed","9ccc71","ffd051","ac71f2","bed9ee","89edbb","ffab65","73e9ff","ffce58","ff7862","cfe3f7"]

static func accepts(slot,k):
	if slot==7:return k>=0 and k<=FRAG
	if slot==ICICLE or slot in SPECIAL_AMMO:return false
	if k==STONE:return slot==GUIDED
	return k in [0,1,3,4,BOUNCE]

# Preserve the existing command for reloading the current magazine.
static func select_kind(k):
	return k+2 if k<6 else k+3

static func equipped(ids):
	var order=loadout(ids)
	var gadget=at_slot(order,5)
	order.erase(gadget)
	return [7]+order+[ICICLE]+([gadget] if gadget!=-1 else [])

static func color(k):
	return Color(colors[k])
# Item IDs are persistent. These numbers are the physical quick slots.
const SLOT_LABEL=["","Снежки и гранаты","Основное","Вторичное","Холодное","Гаджет"]
static func slot_for(id):
	match id:
		7:return 1
		1,3,4,5,6,SNIPER:return 2
		0,2:return 3
		ICICLE:return 4
		GUIDED,ROCKET,TURRET,FORT:return 5
	return -1

static func at_slot(ids,number):
	for id in ids:
		if id is int and slot_for(id)==number:return id
	return -1

static func loadout(raw):
	var result=[]
	if raw is Array:
		for number in [2,3,5]:
			var id=at_slot(raw,number)
			if id!=-1:result.append(id)
	return result
