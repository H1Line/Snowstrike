extends RefCounted

# One dedicated instance hosts one game at a time. Waiting peers have no
# player body, no leader permissions and receive only queue status.
const VPS="31.76.27.247"
const PORT=28998
const ARENAS=[0,2,1,4,0,5]
const MAX_PEERS=60
var waiting={}
var dirty=false

func enqueue(g,id,nick,kit,mode):
	if g.players.has(id) or waiting.has(id):return
	if mode<0 or mode>=ARENAS.size():
		g.net.remove_guest(id,"Это сервер матчмейкинга. Используйте поиск игры")
		return
	waiting[id]=[mode,nick,kit]
	dirty=true

func remove(id):
	if waiting.erase(id):dirty=true

func update(g):
	if !dirty:return
	dirty=false
	var groups={}
	var ready=-1
	# Dictionary iteration preserves arrival order. The first team pair
	# that fills its roster is next, even when another match is running.
	for id in waiting:
		var mode=waiting[id][0]
		if !groups.has(mode):groups[mode]=[]
		groups[mode].append(id)
		if ready<0 and groups[mode].size()==g.seats(mode):ready=mode
	if ready>=0 and g.phase=="lobby" and g.players.is_empty():
		g.chosen_mode=ready
		g.chosen_map=ARENAS[ready]
		g.load_map(g.chosen_map)
		var roster=groups[ready].slice(0,g.seats(ready))
		if g.arena.level and !g.arena.level.errors.is_empty():
			for id in roster:
				remove(id)
				g.net.remove_guest(id,"Сервер не смог загрузить карту")
			return
		g.warmup()
		for id in roster:
			var entry=waiting[id]
			waiting.erase(id)
			g.joined(id,entry[1],-1,entry[2])
		g.start()
		dirty=true
		return
	for id in waiting:
		var mode=waiting[id][0]
		var need=g.seats(mode)
		var count=groups[mode].size()
		g.net.notice.rpc_id(id,["queue",mode,mini(count,need),need,count>=need and g.phase!="lobby"])

func finish(g):
	for id in g.players.keys():
		g.net.remove_guest(id,"")
		g.drop(id)
	dirty=true
