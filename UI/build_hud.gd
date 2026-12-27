extends RefCounted

const KEYS=[KEY_Q,KEY_X,KEY_Z,KEY_V,KEY_G,KEY_I,KEY_6]
const ICONS=[
	[[-14,-10],[14,-10],[14,10],[-14,10],[-14,-10],[0,-10],[0,10]],
	[[-16,4],[-6,-6],[16,-6],[6,4],[-16,4]],
	[[-15,11],[-15,5],[-5,5],[-5,-2],[5,-2],[5,-9],[15,-9]],
	[[-16,8],[0,-10],[16,8],[-16,8],[0,2],[0,-10]],
	[[-11,11],[-9,4],[6,-11],[11,-6],[-4,9],[-11,11]],
	[[-13,-7],[0,-12],[13,-7],[13,7],[0,12],[-13,7],[-13,-7],[0,-2],[13,-7],[0,-2],[0,12]],
	[[-6,10],[-6,-4],[-10,-4],[0,-14],[10,-4],[6,-4],[6,10],[-6,10],[-6,-4],[6,-4]]
]

static func draw(u,p):
	var wood=u.g.arena.level.timber
	var order=u.g.arena.level.supply.orders.get(p.uid)
	var edit=Input.is_physical_key_pressed(KEY_G)
	u.draw_set_transform(Vector2(272,77),0,Vector2.ONE*.76)
	for i in KEYS.size():
		if i==6 and (!order or order.state!=u.g.arena.level.supply.BAG):break
		var hot=Input.is_physical_key_pressed(KEYS[i]) or (i==6 and u.delivery.placing)
		var col=u.gold if hot else u.snow
		var y=193+i*50
		u.plate(1043,y,91,44,u.shade)
		u.plate(1094,y+7,32,30,col,5)
		u.mid(OS.get_keycode_string(KEYS[i]),1110,y+28,18,u.ink,u.heavy)
		var points=PackedVector2Array()
		for xy in ICONS[i]:points.append(Vector2(1071+xy[0],y+22+xy[1]))
		u.draw_polyline(points,col,2.4,true)
		if i==0:u.line(Vector2(1057,y+22),Vector2(1085,y+22),col,2)
		if i==1:u.line(Vector2(1066,y+26),Vector2(1076,y+16),col,2)
	u.draw_set_transform(Vector2.ZERO)
	if p.motion.transit.gliding:
		u.plate(414,493,324,31,u.shade)
		if p.velocity.y>0:u.mid("Дельтаплан",576,514,15,u.blue,u.heavy)
		else:u.key_hint(u.g.prefs.key(6),"Зажми для снижения",432,515)
	if edit:
		var hint="Наведите на постройку"
		if wood.selected:
			var key=wood.selected[0]
			hint="Сменить направление" if key.w==wood.STAIRS else "Сменить сектор"
			u.plate(507,371,138,20,u.shade)
			u.panel(514,379,124.*wood.pieces[key].hp/wood.HP[key.w],5,u.blue)
		u.plate(440,398,272,32,u.shade)
		if wood.selected:u.key_hint("ЛКМ",hint,454,420)
		else:u.mid(hint,576,420,16,u.snow,u.heavy)
