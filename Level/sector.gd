@tool
extends Node3D
@export var key:String=""
@export var title:String=""
## Порядок продвижения атаки по возрастанию. Пропуски допустимы.
@export var order:int=0
@export var final_sector=false
@export var allow_counter=true
## Ноль использует общее время из Match.tres.
@export_range(0,120) var transition_seconds=0.
var zones=[]
var starts=[[],[]]
var boundaries=[]
var gates=[]
func is_section():return true
func label():return title if title!="" else str(name)
func clear():
	zones=[]
	starts=[[],[]]
	boundaries=[]
	gates=[]
