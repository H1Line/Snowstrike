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
var evacuating=-1
var sectors=[]
var progress=[]
var controlled=[]
var status=[]
var counts=[]
var lives=0
var spent=0
var entry=0
var paid={}
var remaining=0.
var hold=0.
var saved=[]
var wave_checked=false
var uses=0
signal horn_sound
signal changed

func bind(map):
	level=map
	reserve=preload("res://Level/Balance/DistrictReserves.tres") if map and map.has_meta("district") else preload("res://Level/Balance/Reserves.tres")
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
	saved=[]
	remaining=0.
	previous=-1
	evacuating=-1
	phase=Phase.WAITING if waiting else (Phase.PREPARATION if r.prep>0 else Phase.NORMAL)
	open_sector(0)
	level.reset()

func clear_progress():
	hold=0.
	progress=[]
	controlled=[]
	status=[]
	counts=[]
	for zone in current().zones:
		zone.show_claim(false)
		progress.append(0.)
		controlled.append(false)
		status.append(IDLE)
		counts.append([0,0])

func current():
	return level.sections[sector]

func letter():
	return String.chr(65+sector)

func code(index):
	return letter()+str(index+1)

func open_sector(index):
	sector=index
	spent=0
	entry=lives
	wave_checked=false
	clear_progress()
	level.activate(sector,previous,evacuating)
	changed.emit()

func pack():
	return [sector,lives,progress,status,phase,remaining,previous,uses,counts,spent,entry,evacuating,hold,controlled]

func read(a):
	sector=a[0]
	lives=a[1]
	progress=a[2]
	status=a[3]
	phase=a[4]
	remaining=a[5]
	previous=a[6]
	uses=a[7]
	counts=a[8]
	spent=a[9]
	entry=a[10]
	evacuating=a[11]
	hold=a[12]
	controlled=a[13]
	if level:
		level.activate(sector,previous,evacuating)
		for i in status.size():current().zones[i].show_claim(controlled[i])

func spawn_marker(team,rank):
	var list=current().starts[team]
	return list[rank%list.size()]

func goal(id=0):
	var targets=[]
	for i in progress.size():
		if eligible(current().zones[i]):targets.append(sectors[sector][i])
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

func check_counter(players):
	if !can_counter():return
	var total=0
	var out=0
	var defenders=0
	for p in players.values():
		if p.team==attack:
			total+=1
			if p.hp<=0:out+=1
		elif p.hp>0:defenders+=1
	if out*2<=total:
		wave_checked=false
	elif !wave_checked and defenders>0:
		wave_checked=true
		if randf()<counter.chance:start_counter()

func start_counter():
	if !can_counter():return
	saved=[progress,status,hold,controlled]
	clear_progress()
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
		hold=saved[2]
		controlled=saved[3]
		for i in status.size():current().zones[i].show_claim(controlled[i])
	saved=[]
	changed.emit()

func transition(direction):
	phase=Phase.ADVANCE if direction>0 else Phase.RETREAT
	previous=sector
	if evacuating==sector+direction:evacuating=-1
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
	controlled[i]=true
	z.show_claim(true)
	if phase==Phase.NORMAL and !paid.has(z):
		paid[z]=true
		r.scores[attack]+=1
		if !z.final_zone:lives+=z.reward if z.reward>=0 else reserve.first_capture
	changed.emit()

func controls_sector():
	for i in controlled.size():
		var z=current().zones[i]
		if z.required and eligible(z) and !controlled[i]:return false
	return !controlled.is_empty()

func hold_paused():
	for i in status.size():
		if status[i]==REVERSING and current().zones[i].required:return true
	return false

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
	if evacuating>=0 and !players.values().any(func(p):return p.hp>0 and level.needs_exit(p.position)):
		evacuating=-1
		level.activate(sector,previous)
		changed.emit()
	if phase in [Phase.ADVANCE,Phase.RETREAT]:
		remaining=maxf(0.,remaining-dt)
		if remaining<=0:
			evacuating=previous
			previous=-1
			phase=Phase.NORMAL
			level.activate(sector,previous,evacuating)
			changed.emit()
		return
	check_counter(players)
	for pair in counts:
		pair[0]=0
		pair[1]=0
	for p in players.values():
		if p.hp<=0 or p.team not in [0,1] or !p.is_inside_tree() or !p.can_process():continue
		for i in level.occupied(p.position):counts[i][p.team]+=1
	var just_captured=false
	for i in progress.size():
		var z=current().zones[i]
		if !eligible(z):continue
		var diff=counts[i][0]-counts[i][1]
		if phase==Phase.COUNTER:diff=-diff
		var mult=1.+(mini(absi(diff),capture.max_advantage)-1)*capture.extra_speed
		var full=progress[i]>=1.
		if diff>0 and !full:
			status[i]=TAKING
			progress[i]+=dt*mult/(z.seconds if z.seconds>0 else capture.seconds)
			if progress[i]>=.999999:
				if z.required and !controlled[i]:just_captured=true
				claim(r,i)
		elif diff<0 and progress[i]>0.:
			progress[i]=maxf(0.,progress[i]-dt*mult*(z.reversal if z.reversal>=0 else capture.reversal))
			if progress[i]<.000001:progress[i]=0.
			status[i]=REVERSING if progress[i]>0. else IDLE
			if controlled[i] and progress[i]==0.:
				controlled[i]=false
				z.show_claim(false)
				changed.emit()
		elif diff==0 and counts[i][0]>0:
			status[i]=CONTESTED
		else:
			status[i]=DONE if controlled[i] else IDLE
	var complete=controls_sector()
	var contested=hold_paused()
	# Simultaneous control is required. An enemy lead pauses the hold. A full
	# reversal cancels it. Never credit the time spent taking the last site.
	if !complete:hold=0.
	elif !contested and !just_captured:hold+=dt
	var secured=complete and !contested and hold+.000001>=capture.hold_seconds
	if phase==Phase.COUNTER:
		remaining=maxf(0.,remaining-dt)
		if secured or remaining<=0:resolve(r,secured)
	elif secured:
		if current().final_sector:finish(r,attack)
		else:transition(1)
