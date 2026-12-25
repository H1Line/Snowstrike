extends RefCounted
const items=[
	preload("res://Inventory/0.tres"),
	preload("res://Inventory/1.tres"),
	preload("res://Inventory/2.tres"),
	preload("res://Inventory/3.tres"),
	preload("res://Inventory/4.tres"),
	preload("res://Inventory/5.tres"),
	preload("res://Inventory/6.tres"),
	preload("res://Inventory/7.tres"),
]
const names=["Снег","Лёд","Лечение","Жёлтый","Мороз","Пудра"]
const colors=["fffaff","94ceed","9ccc71","ffd051","ac71f2","e9a486"]
static func color(k):
	return Color(colors[k])