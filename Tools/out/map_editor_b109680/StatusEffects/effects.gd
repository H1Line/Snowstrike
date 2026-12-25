extends RefCounted
# Seconds, reapplication policy, upper bound
const rules={"lemon":[4.1,"refresh",4.1],"cold":[2.4,"extend",4.0],"shield":[1.45,"keep",1.45]}
var times={}
var source=0
var pulse=0.0
func apply(id,who=0):
	var r=rules[id]
	if times.has(id) and r[1]=="keep":
		return
	times[id]=minf(r[2],r[0]+(times.get(id,0.0) if r[1]=="extend" else 0.0))
	if id=="lemon":
		source=who
func step(dt):
	var damage=0
	for k in times.keys():
		if k=="lemon":
			pulse+=minf(times[k],dt)
			if pulse>=0.99999:
				pulse-=1.0
				damage+=3
		times[k]-=dt
		if times[k]<=0:
			times.erase(k)
			if k=="lemon":
				pulse=0
	return damage