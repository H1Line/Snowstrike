extends RefCounted
const titles=["Снежное превосходство","Захват снеговика","Заморозка","Наступление и оборона","Лига 5×5","Мегабитва"]
const MEGA=5
const RESPAWNS=3
var contested=false
var mode=0
var scores=[0,0]
const MATCH_SECONDS=15*60.0
var time=MATCH_SECONDS
var prep=0.0
var flags=[0,0]
var zone=0.0
var winner=-1
var round_no=1
var inter=0.0
var bases=[Vector3(-24,0,0),Vector3(24,0,0)]
var assault=preload("res://GameModes/assault.gd").new()
var limit=25
signal round_start
signal announce(text)

func reset(which,waiting=false):
	mode=which
	contested=false
	scores=[0,0]
	time=90.0 if mode==4 else MATCH_SECONDS
	prep=0.0
	flags=[0,0]
	zone=0
	winner=-1
	round_no=1
	inter=0
	if mode==MEGA:time=0.
	if mode==3:assault.begin(self,waiting)

func pack():
	return [mode,scores,time,prep,flags,zone,winner,round_no,inter,assault.pack() if mode==3 else []]

func read(a):
	mode=a[0]
	scores=a[1]
	time=a[2]
	prep=a[3]
	flags=a[4]
	zone=a[5]
	winner=a[6]
	round_no=a[7]
	inter=a[8]
	if mode==3:assault.read(a[9])

func point(id=0):
	if mode!=3:return Vector3.ZERO
	return assault.goal(id)

func eliminated(p):
	if mode==0:scores[1-p.team]+=1
	if mode in [2,4] or (mode==MEGA and p.deaths>RESPAWNS):p.wait=-1.0
	for i in 2:
		if flags[i]==p.uid:flags[i]=0

func step(dt,players):
	if mode==3:
		assault.step(self,dt,players)
		return
	if inter>0:
		inter-=dt
		if inter<=0:
			round_no+=1
			time=90
			prep=assault.config.preparation
			zone=0
			round_start.emit()
		return
	if prep>0:
		prep=maxf(0.,prep-dt)
		if prep<.000001:prep=0.
		return
	time+=dt if mode==MEGA else -dt
	var live=[0,0]
	var all_count=[0,0]
	var nearby=[0,0]
	for p in players.values():
		var t=p.team
		all_count[t]+=1
		if p.hp<=0:
			if mode==MEGA and p.wait>0:live[t]+=1
			if mode==2:
				var helped=false
				for mate in players.values():
					if mate.team==t and mate.hp>0 and mate.cmd[4]&64 and mate.position.distance_to(p.position)<2.6:
						helped=true
				p.rescue=p.rescue+dt if helped else 0
				if p.rescue>=1.5:
					p.spawn(p.position,p.yaw)
					announce.emit(p.nick+" снова в игре")
			continue
		live[t]+=1
		if p.position.distance_to(point())<3.6:nearby[t]+=1
		if mode==1:
			if flags[1-t]==0 and p.position.distance_to(bases[1-t])<2.2:
				flags[1-t]=p.uid
				announce.emit(p.nick+" забрал снеговика")
			if flags[1-t]==p.uid and flags[t]==0 and p.position.distance_to(bases[t])<2.2:
				flags[1-t]=0
				scores[t]+=1
				announce.emit(p.nick+" принёс очко")
	if mode==MEGA:
		scores=live
		contested=contested or all_count.min()>0
		if contested and live.min()==0:
			winner=live.find(live.max()) if live[0]!=live[1] else 2
	elif mode==4:
		if nearby[0]*nearby[1]==0:
			zone+=clampi(nearby[0]-nearby[1],-1,1)*dt/12
		if time<=0 or (all_count.min()>0 and (live.min()==0 or absf(zone)>=1)):
			var result=zone+live[0]-live[1] if absf(zone)<1 else zone
			if result!=0:scores[0 if result>0 else 1]+=1
			inter=3.0
			announce.emit("Раунд завершён")
		if scores.max()>=3:winner=scores.find(scores.max())
	elif mode==2 and all_count.min()>0 and live.min()==0:
		winner=live.find(live.max()) if live[0]!=live[1] else 2
	elif time<=0 or scores.max()>=(3 if mode==1 else limit):
		var value=live if mode==2 else scores
		winner=value.find(value.max()) if value[0]!=value[1] else 2
