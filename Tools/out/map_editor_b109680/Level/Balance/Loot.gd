@tool
extends Resource
## Порядок весов соответствует шести видам снега в каталоге и семи предметам.
@export var snow_weights=PackedFloat32Array([6,1,1,1,1,1])
@export var item_weights=PackedFloat32Array([1,1,1,1,1,1,1])
@export_range(1,200) var amount=12
func valid_table():
	if snow_weights.size()!=6 or item_weights.size()!=7:return false
	var positive=false
	for weight in snow_weights+item_weights:
		if !is_finite(weight) or weight<0:return false
		if weight>0:positive=true
	return positive

func roll():
	var weights=snow_weights+item_weights
	var total=0.
	for value in weights:total+=maxf(0.,value)
	if total<=0:return -1
	var pick=minf(randf(),.9999999)*total
	for i in weights.size():
		pick-=maxf(0.,weights[i])
		if pick<0:return i
	return weights.size()-1
