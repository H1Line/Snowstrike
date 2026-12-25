extends VBoxContainer
var game
func _process(_dt):
	visible=game.ui.active and game.rules.mode==3 and game.phase=="play" and game.players.has(game.net.local)
	if !visible:return
	var s=game.rules.assault
	var p=game.players[game.net.local]
	var sizes=[0,0]
	for user in game.players.values():sizes[user.team]+=1
	$State.text="%s   ·   %s   ·   %d × %d   ·   Резерв %d"%["Атака" if p.team==0 else "Оборона",s.current().label(),sizes[0],sizes[1],s.lives]
	var labels=[]
	for i in s.progress.size():
		var z=s.current().zones[i]
		if s.eligible(z):
			labels.append("%s  %d%%"%[z.label(),floori(s.progress[i]*100.)])
	$Zones.text="     ".join(labels)
	var message=""
	var time_left=ceili(s.remaining)
	var has_horn=p.team==1 and s.horn
	$Icon.visible=has_horn and s.level.horn!=null and s.level.horn.icon!=null
	if $Icon.visible:$Icon.texture=s.level.horn.icon
	match s.phase:
		s.Phase.PREPARATION:message="Подготовка   %d с"%ceili(game.rules.prep)
		s.Phase.ADVANCE:message="Перейдите вперёд   ·   %d с"%time_left
		s.Phase.RETREAT:message="Вернитесь в предыдущий сектор   ·   %d с"%time_left
		s.Phase.COUNTER:message="ПЕРЕЛОМ   %d с   ·   %s"%[time_left,"Удерживайте территории" if p.team==0 else "Захватывайте территории"]
		s.Phase.NORMAL:
			if has_horn:
				message="Горн Надежды   ·   %s   %d/%d"%["Голос принят" if s.votes.has(p.uid) else "V — голосовать",s.votes.size(),s.counter.votes]
	$Event.text=message
