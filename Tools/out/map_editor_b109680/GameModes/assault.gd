extends RefCounted

enum Phase { WAITING, PREPARATION, NORMAL, ADVANCE, COUNTER, RETREAT, FINISHED }
enum { IDLE, TAKING, CONTESTED, DONE, REVERSING }
const attack=0
var config=preload("res://Level/Balance/Match.tres")
var reserve=preload("res://Level/Balance/Reserves.tres")
var capture=preload("res://Level/Balance/Capture.tres")
var counter=preload("res://Level/Balance/Counter.tres")
var level
var phase=Phase.WAITING
var sector=0
var previous=-1
var sectors=[]
var progress=[]
var status=[]
var counts=[]
var lives=0
var spent=0
var entry=0
var paid={}
var remaining=0.
var saved=[]
var horn=false
var votes={}
var searches=0
var uses=0
signal horn_sound
signal changed

func bind(map):
	level=map
	sectors=[]
	if !level:return
	for s in level.sections:
		var sites=[]
		for z in s.zones:sites.append(z.center())
		sectors.append(sites)

func begin(r,waiting=false):
	r.time=0.
	r.prep=0. if waiting else config.preparation
	lives=reserve.initial
	paid.clear()
	uses=0
	horn=false
	saved=[]
	votes.clear()
	remaining=0.
	previous=-1
	phase=Phase.WAITING if waiting else (Phase.PREPARATION if r.prep>0 else Phase.NORMAL)
	open_sector(0)
	level.reset()

func clear_progress():
	progress=[]
	status=[]
	counts=[]
	for zone in current().zones:
		zone.show_claim(false)
		progress.append(0.)
		status.append(IDLE)
		counts.append([0,0])

func current():
	return level.sections[sector]

func open_sector(index):
	sector=index
	spent=0
	entry=lives
	searches=0
	clear_progress()
	level.activate(sector,previous)
	changed.emit()

func pack():
	return [sector,lives,progress,status,phase,remaining,previous,horn,votes,uses,counts,spent,entry,searches]

func read(a):
	sector=a[0]
	lives=a[1]
	progress=a[2]
	status=a[3]
	phase=a[4]
	remaining=a[5]
	previous=a[6]
	horn=a[7]
	votes=a[8]
	uses=a[9]
	counts=a[10]
	spent=a[11]
	entry=a[12]
	searches=a[13]
	if level:
		level.activate(sector,previous)
		for i in status.size():current().zones[i].show_claim(status[i]==DONE)

func spawn_marker(team,rank):
	var list=current().starts[team]
	return list[rank%list.size()]

func goal(id=0):
	var targets=[]
	for i in progress.size():
		if status[i]!=DONE and eligible(current().zones[i]):targets.append(sectors[sector][i])
	if targets.is_empty():return sectors[sector][0]
	var rank=(-id-1)>>1 if id<0 else id
	return targets[rank%targets.size()]

func can_respawn(team):
	return team!=attack or lives>0

func respawned(team):
	if team==attack:
		lives-=1
		spent+=1
		changed.emit()

func can_counter():
	return phase==Phase.NORMAL and sector>0 and current().allow_counter and uses<counter.uses and current().zones.any(func(z):return z.required and z.in_counter)

func search(p):
	if p.team==attack or p.hp<=0 or horn or !can_counter():return false
	if spent<ceili(entry*counter.spent_fraction):return false
	searches+=1
	if searches<counter.guarantee and randf()>=counter.chance:return false
	horn=true
	changed.emit()
	return true

func vote(p):
	if !horn or !can_counter() or p.team==attack or p.hp<=0 or p.uid<=0 or votes.has(p.uid):return
	votes[p.uid]=true
	changed.emit()
	if votes.size()>=counter.votes:start_counter()

func start_counter():
	if !can_counter():return
	saved=[progress,status]
	clear_progress()
	horn=false
	votes.clear()
	uses+=1
	phase=Phase.COUNTER
	remaining=counter.seconds
	horn_sound.emit()
	changed.emit()

func resolve(r,success):
	if phase!=Phase.COUNTER:return
	if success:
		r.announce.emit("Перелом удался. Отступление")
		transition(-1)
	else:
		r.announce.emit("Перелом остановлен")
		phase=Phase.NORMAL
		remaining=0.
		progress=saved[0]
		status=saved[1]
		for i in status.size():current().zones[i].show_claim(status[i]==DONE)
	saved=[]
	changed.emit()

func transition(direction):
	phase=Phase.ADVANCE if direction>0 else Phase.RETREAT
	previous=sector
	remaining=current().transition_seconds
	if remaining<=0:remaining=config.transition_seconds
	open_sector(sector+direction)

func finish(r,team):
	r.winner=team
	phase=Phase.FINISHED
	remaining=0.
	changed.emit()

func eligible(z):
	return phase!=Phase.COUNTER or z.in_counter

func claim(r,i):
	if status[i]==DONE or phase not in [Phase.NORMAL,Phase.COUNTER]:return
	var z=current().zones[i]
	if !eligible(z):return
	status[i]=DONE
	progress[i]=1.
	z.show_claim(true)
	if phase==Phase.NORMAL and !paid.has(z):
		paid[z]=true
		r.scores[attack]+=1
		if !z.final_zone:lives+=z.reward if z.reward>=0 else reserve.first_capture
	changed.emit()

func step(r,dt,players):
	if phase in [Phase.WAITING,Phase.FINISHED]:return
	if phase==Phase.PREPARATION:
		r.prep=maxf(0.,r.prep-dt)
		if r.prep<.000001:
			r.prep=0.
			phase=Phase.NORMAL
		return
	if lives==0 and !players.values().any(func(p):return p.team==attack and p.hp>0):
		finish(r,1-attack)
		return
	if phase in [Phase.ADVANCE,Phase.RETREAT]:
		remaining=maxf(0.,remaining-dt)
		if remaining<=0:
			previous=-1
			phase=Phase.NORMAL
			level.activate(sector,previous)
			level.recover(players,self)
			changed.emit()
		return
	for pair in counts:
		pair[0]=0
		pair[1]=0
	for p in players.values():
		if p.hp<=0 or p.team not in [0,1] or !p.is_inside_tree() or !p.can_process():continue
		for i in level.occupied(p.position):counts[i][p.team]+=1
	var complete=true
	for i in progress.size():
		var z=current().zones[i]
		if !eligible(z) or status[i]==DONE:continue
		var diff=counts[i][0]-counts[i][1]
		if phase==Phase.COUNTER:diff=-diff
		var mult=mini(absi(diff),capture.max_advantage)
		if diff>0:
			status[i]=TAKING
			progress[i]+=dt*mult/(z.seconds if z.seconds>0 else capture.seconds)
			if progress[i]>=.999999:claim(r,i)
		elif diff<0:
			status[i]=REVERSING
			progress[i]=maxf(0.,progress[i]-dt*mult*(z.reversal if z.reversal>=0 else capture.reversal))
		else:status[i]=CONTESTED if counts[i][0]>0 else IDLE
		if z.required and status[i]!=DONE:complete=false
	if phase==Phase.COUNTER:
		remaining=maxf(0.,remaining-dt)
		if complete or remaining<=0:resolve(r,complete)
	elif complete:
		if current().final_sector:finish(r,attack)
		else:transition(1)
