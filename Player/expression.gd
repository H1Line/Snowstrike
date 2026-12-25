extends RefCounted
# Rows and columns follow Tools/portrait.py. Use stepped drawings, never crossfade pupils.
enum { REST, HALF, CLOSED, LEFT, RIGHT, SMILE, GRIN, LAUGH,
	FOCUS, STRAIN, THROW, HIT, WIDE, SQUINT, BLINK_FOCUS, HALF_SMILE }
var frame=REST
var previous_hp=-1
var hurt=0.
var cast=0.

func advance(dt,t,menu,hp,draw,thrown,focused,fast):
	hurt=maxf(0.,hurt-dt)
	cast=maxf(0.,cast-dt)
	if hp<previous_hp:
		hurt=.34
		cast=0.
	previous_hp=hp
	if thrown:cast=.32
	frame=choose(t,menu,draw,focused,fast)
	return frame

func choose(t,menu,draw,focused,fast):
	if hurt>0.:
		if hurt>.19:return HIT
		return STRAIN if hurt>.08 else FOCUS
	if cast>0.:
		if cast>.16:return THROW
		return STRAIN if cast>.08 else FOCUS
	if draw>.01:return STRAIN if draw>.88 else FOCUS
	var phase=fposmod(t,12.6)
	var blink=minf(absf(phase-1.82),minf(absf(phase-5.01),absf(phase-9.78)))
	if menu:
		if phase>2.06 and phase<2.86:return LEFT
		if phase>7.72 and phase<8.39:return RIGHT
		if phase>4.22 and phase<5.84:
			if blink<.075:return LAUGH
			if blink<.13:return HALF_SMILE
			if phase>4.52 and phase<5.57:return GRIN
			return SMILE
	elif fast:return WIDE
	if blink<.041:return BLINK_FOCUS if focused else CLOSED
	if blink<.091:return SQUINT if focused else HALF
	return FOCUS if focused else REST
