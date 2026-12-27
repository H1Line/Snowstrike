extends RefCounted
# Keep the two lines and pixel trail in sync with the standalone launcher.
const WHITE=Color("f6f9ff")
const BLUE=Color("508aff")
const GLYPHS={
	"S":[30,49,48,30,3,35,30],"N":[51,59,59,63,55,55,51],
	"O":[30,51,51,51,51,51,30],"W":[99,99,107,107,127,119,99],
	"T":[63,63,12,12,12,12,12],"R":[62,51,51,62,54,51,51],
	"I":[30,30,12,12,12,30,30],"K":[51,54,60,56,60,54,51],
	"E":[63,48,48,62,48,48,63]
}

static func stamp(u,word,x,y,unit):
	for ch in word:
		var width=7 if ch=="W" else 6
		for row in 7:
			for col in width:
				if GLYPHS[ch][row] & (1<<(width-1-col)):
					var pixel=Rect2(x+col*unit,y+row*unit,unit,unit)
					u.draw_rect(Rect2(pixel.position+Vector2(0,unit),pixel.size),Color("2858b8"))
					u.draw_rect(pixel,WHITE.lerp(BLUE,row*.065))
		x+=(width+1)*unit

static func draw(u,x,y,unit):
	u.draw_set_transform(Vector2(x,y),0,Vector2.ONE*(unit/5.))
	stamp(u,"SNOW",0,0,5)
	# Snowball and its trail share the lettering grid.
	for i in 3:
		u.draw_rect(Rect2(150-i%2*10,5+i*10,30,5),Color("ffd582"))
	for row in 7:
		var inset=[2,1,0,0,0,1,2][row]
		u.draw_rect(Rect2(170+inset*5,row*5,35-inset*10,5),WHITE if row<5 else BLUE)
	stamp(u,"STRIKE",0,46,5)
	u.draw_set_transform(Vector2.ZERO)
