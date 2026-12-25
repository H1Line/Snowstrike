@tool
extends Resource
## Доля входного резерва сектора, потраченная на возрождения.
@export_range(0,1,0.01) var spent_fraction=0.25
@export_range(0,1,0.01) var chance=0.12
@export_range(1,100) var guarantee=6
@export_range(1,5) var votes=3
@export_range(1,600) var seconds=90.0
@export_range(1,10) var uses=1
