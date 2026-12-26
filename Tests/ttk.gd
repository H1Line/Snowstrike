extends SceneTree
# Lower bound for a duel. Count from first contact, holding range constant.
# Every snowball in a volley connects. Travel time therefore cancels out.
var sim=preload("res://Snowballs/simulation.gd").new()
var source=preload("res://Player/player.tscn").instantiate()
var target=preload("res://Player/player.tscn").instantiate()

func _initialize():
	run.call_deferred()

func measure(slot,kind,hold):
	source.configure([[slot],[]])
	source.bag[kind]=60
	source.slot=slot
	source.kind=kind
	source.spawn(Vector3.ZERO,0)
	target.spawn(Vector3.RIGHT*8,0)
	target.effects.times.clear()
	var start=-1
	var volleys=0
	for tick in 1200:
		var flags=16 if slot!=7 or source.wind_ticks<hold else 0
		source.equip([tick,Vector2.ZERO,0.,0.,flags,slot,0])
		source.throw_tick(flags,sim)
		if sim.balls.is_empty():continue
		if start<0:start=tick
		volleys+=1
		for ball in sim.balls.values():
			sim.affect(target,kind,ball[8],source.uid,source.team)
		sim.balls.clear()
		if target.hp<=0:
			print("%s %s hold=%d hits=%d ticks=%d seconds=%.2f"%[source.C.items[slot].title,source.C.names[kind],hold,volleys,tick-start,(tick-start)/60.])
			return tick-start
	return -1

func run():
	root.add_child(source)
	root.add_child(target)
	source.uid=1
	source.team=0
	target.team=1
	sim.hit.connect(func(p,amount,_owner,_headshot):p.hp-=amount)
	var failures=0
	for kind in [0,1]:
		for slot in source.C.items.size():
			# One-shot rockets and deployables have their own checks in deployment.gd.
			if slot in source.C.SPECIAL_AMMO or slot==source.C.ICICLE:continue
			for hold in ([1,48] if slot==7 else [0]):
				var ticks=measure(slot,kind,hold)
				var limit=156 if slot==source.C.GUIDED else (135 if slot==7 else 90)
				if ticks<36 or ticks>limit:failures+=1
	print("FAILURES ",failures)
	quit(failures)
