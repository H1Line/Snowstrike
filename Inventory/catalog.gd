extends RefCounted
const SNIPER=8 # Slot 7 remains the bare hand in saves and network commands.
const GUIDED=9
const ROCKET=10
const TURRET=11
const FORT=12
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
]
const names=["Снег","Лёд","Лечение","Жёлтый","Мороз","Пудра"]
const colors=["fffaff","94ceed","9ccc71","ffd051","ac71f2","e9a486"]
static func color(k):
	return Color(colors[k])
# Item IDs are persistent. These numbers are the physical quick slots.
const SLOT_LABEL=["","Снежки","Основное","Вторичное","Гаджет"]
static func slot_for(id):
	match id:
		7:return 1
		1,3,4,5,6,SNIPER:return 2
		0,2:return 3
		GUIDED,ROCKET,TURRET,FORT:return 4
	return -1

static func at_slot(ids,number):
	for id in ids:
		if id is int and slot_for(id)==number:return id
	return -1

static func loadout(raw):
	var result=[]
	if raw is Array:
		for number in range(2,5):
			var id=at_slot(raw,number)
			if id!=-1:result.append(id)
	return result
