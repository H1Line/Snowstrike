@tool
extends Resource
@export_range(0.1,300) var seconds=20.0
## Доля шкалы за секунду при перевесе обороны.
@export_range(0,1,0.001) var reversal=0.025
@export_range(1,5) var max_advantage=3
## Бонус за каждого дополнительного игрока в перевесе.
@export_range(0,1,.05) var extra_speed=.25
## Сколько секунд все необходимые территории должны оставаться под контролем.
@export_range(0,60,.5) var hold_seconds=5.
