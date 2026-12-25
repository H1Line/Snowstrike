extends RefCounted

# Viewed down the throw axis, the world-space path projects onto the
# crosshair. Offset the near end toward the hand, keeping contact exact.
static func paint(ui,camera,guide,ticks):
	if camera.is_position_behind(guide.point):return Vector2.ZERO
	var end=camera.unproject_position(guide.point)
	if !camera.get_viewport().get_visible_rect().has_point(end):return Vector2.ZERO
	var distance=camera.global_position.distance_to(guide.point)
	var size=clampf(distance*.075,.56,1.)
	var alpha=smoothstep(5.,10.,float(ticks))
	if alpha<=0:return Vector2.ZERO
	var start=Vector2(817,562)
	var top=end.y-lerpf(50.,132.,size)
	var points=PackedVector2Array()
	var colors=PackedColorArray()
	var a=Vector2(690,top+30)
	var b=Vector2(end.x,top-34)
	for i in 41:
		var t=i/40.
		points.append(start.bezier_interpolate(a,b,end,t))
		colors.append(Color(1.,1.,1.,alpha*smoothstep(.01,.49,t)))
	for layer in [[10.,Color(.28,.39,.53,.14)],[8.,Color(.95,.97,1.,.16)],[5.,Color(1.,1.,1.,.32)],[2.5,Color(1.,1.,1.,.85)]]:
		var tint=colors.duplicate()
		for i in tint.size():tint[i]*=layer[1]
		ui.draw_polyline_colors(points,tint,layer[0],true)
	if guide.normal==Vector3.ZERO:return Vector2.ZERO
	var facing=absf(guide.normal.dot((guide.point-camera.global_position).normalized()))
	var radius=clampf(150./maxf(distance,.1),7.,16.)
	var ellipse=Vector2(radius,radius*lerpf(.28,1.,facing))
	for i in 12:
		var at=end+Vector2.RIGHT.rotated(TAU*i/12.)*ellipse
		ui.draw_circle(at,1.9,Color(.12,.2,.3,.46*alpha),true,-1,true)
		ui.draw_circle(at,1.23,Color(1.,1.,1.,alpha),true,-1,true)
	ui.draw_circle(end,3.8,Color(.15,.23,.31,.58*alpha),true,-1,true)
	ui.draw_circle(end,2.4,Color(1.,1.,1.,alpha),true,-1,true)
	return end