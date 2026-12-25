@tool
extends Resource
@export_range(0.1,300) var seconds=12.0
## Доля шкалы за секунду при перевесе обороны.
@export_range(0,1,0.001) var reversal=0.07
@export_range(1,5) var max_advantage=3
