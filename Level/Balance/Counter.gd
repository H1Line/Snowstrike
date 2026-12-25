@tool
extends Resource
## Один бросок на волну, когда выбыло больше половины атакующих.
@export_range(0,1,0.01) var chance=0.35
@export_range(1,600) var seconds=90.0
@export_range(1,10) var uses=1
