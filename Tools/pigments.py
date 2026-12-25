"""Generate original colour studies for the winter rig and tileable dry brush channels.
Run with Python, Pillow and numpy. Coordinates are in the unwrapped cloth panels.
"""
from pathlib import Path
import math
import random as rng
import numpy as np
from PIL import Image, ImageDraw

dest = Path(__file__).resolve().parents[1] / "Assets/paint"
dest.mkdir(exist_ok=True)
rng.seed(98)
W,H = 1024,512

def strokes(n, size, slope):
    layer = Image.new("L", (512,512),128)
    pen = ImageDraw.Draw(layer)
    for _ in range(n):
        x,y = rng.randrange(512), rng.randrange(512)
        length = rng.uniform(.25,1.3)*size
        width = length*rng.uniform(.05,.4)
        alpha = rng.randint(55,202)
        angle = rng.uniform(-.42,.42)+slope
        u,v = math.cos(angle),math.sin(angle)
        outline = [(x+u*i*length-v*j*width,y+v*i*length+u*j*width)
            for i,j in [(0,.45),(.09,0),(.7,.12),(.94,-.12),(.89,.15),(1,.19),(.76,.71),(.87,.75),(.16,1)]]
        for dx in [-512,0,512]:
            for dy in [-512,0,512]:
                if -size*2<x+dx<512+size*2 and -size*2<y+dy<512+size*2:
                    pen.polygon([(i+dx,j+dy) for i,j in outline],alpha)
    return layer

brush=Image.merge("RGB",[strokes(264,138,-.39),strokes(1380,47,.31),strokes(8300,17,-.63)])
brush.save(dest/"Gouache.png")
grain=np.tile((np.array(brush,dtype=float)-128) @ [.135,.087,.044],(1,2))
def start(stops):
    global im,d
    colors = np.array([list(bytes.fromhex(c)) for _,c in stops])
    row = np.stack([np.interp(np.arange(H),[y for y,_ in stops],v) for v in colors.T],axis=-1)
    im=Image.fromarray(np.repeat(row[:,None,:],W,1).astype('uint8'))
    d=ImageDraw.Draw(im,"RGBA")
def poly(c,*points):
    d.polygon(points,fill="#"+c)
def finish(name,amount=.29):
    arr=np.array(im,dtype=float)
    # Broken edges on the lit plane and a cooler, quieter pigment in shade.
    arr+=grain[...,None]*np.minimum(1,arr/85)*amount
    Image.fromarray(arr.clip(0,255).astype('uint8')).save(dest/(name+".png"))

from portrait import render
render(dest,grain)

start([(0,"ffba6f"),(88,"de5030"),(237,"ad3041"),(314,"432539"),(332,"25314a"),(481,"191931"),(512,"563449")])
for x in range(0,1024,40):
    poly("ff97621c",x-9,270,x+6,127,x+15,108,x+7,255)
    poly("20163069",x,347,x+8,476,x+16,481,x+10,341)
    poly("70869f43",x+7,343,x+14,433,x+15,351)
poly("ffac56",0,323,1024,323,1024,337,0,337)
poly("557084",0,469,1024,469,1024,481,0,481)
finish("Hat")
start([(0,"303451"),(58,"1a1b30"),(85,"f4703f"),(204,"cf4334"),(422,"9c3041"),(473,"541e33"),(480,"202139"),(512,"273850")])
# Large cloth planes break at the shoulder and gather at the waistband.
poly("ffbd6459",337,105,497,91,448,154,462,147,391,190,307,168)
poly("8e1e3c66",665,97,729,196,633,389,563,414,617,267)
poly("8e1e3c6b",295,396,432,433,502,422,503,474,299,474)
poly("8e1e3c6b",523,433,608,389,754,401,753,474,523,474)
for side in [-1,1]:
    def seam(c,*points):
        poly(c,*[512+side*x if i%2==0 else x for i,x in enumerate(points)])
    seam("712035",6,216,103,248,112,252,95,255,5,223)
    seam("fc8951",6,211,97,245,6,216)
    seam("652038",66,358,98,300,108,301,75,369)
    seam("ff9655",71,342,98,300,87,309)
poly("382037",503,68,523,68,523,480,503,480)
poly("ffbc64",509,68,515,68,515,467,509,467)
for y in range(86,463,21):
    poly("a34c3b",509,y,515,y+2,515,y+8,509,y+6)
poly("ffae4f",0,76,1024,76,1024,88,0,88)
finish("Jacket")
start([(0,"191b34"),(161,"384966"),(273,"303d57"),(404,"1f253e"),(512,"25243f")])
poly("455b768f",361,65,521,80,480,206,426,258,376,249)
poly("1e213e99",592,94,651,183,624,376,517,418,544,353,506,346,595,294)
poly("1c1e39ad",391,337,526,362,537,369,493,369,570,399,417,371)
poly("7686a46d",401,312,519,345,480,342,488,346,436,335)
poly("6c879577",404,392,474,398,435,408)
poly("1c1e39a8",160,305,202,368,334,351,281,347,214,348)
finish("Pants",.21)
start([(0,"b34e2c"),(54,"e0803e"),(65,"362439"),(130,"463449"),(298,"283047"),(362,"4e5366"),(397,"171c30"),(443,"14192b"),(448,"bd8350"),(512,"613945")])
for y in [135,194,249]:
    poly("f0ab65",442,y,588,y+18,580,y+36,448,y+13)
    poly("ffe3a2",446,y,577,y+17,495,y+14)
poly("7588a3",431,336,490,301,558,304,584,317,497,310)
finish("Boots",.22)
start([(0,"263451"),(87,"22253f"),(96,"28243f"),(157,"2b2941"),(358,"354259"),(488,"1b1b31"),(512,"30415b")])
for x in range(0,1024,128):
    poly("16142bd6",x+33,141,x+6,278,x+9,387,x+19,289)
    poly("7183a091",x+22,187,x+47,108,x+34,186,x+30,165)
    poly("64788d9a",x+9,368,x+81,344,x+41,361)
poly("597291",0,63,1024,63,1024,76,0,76)
finish("Mittens",.20)

# Eight-by-eight legacy UV layout, repainted at 64px per swatch.
palette="17223b 344664 586881 9daec0 e6f5ff fff6dc c64540 dc714a 2364a4 4c9fbe 8ed0e3 e8a848 964438 603848 855746 392d46 236462 338978 a5c5e1 6989b5 7d8699 b4b2b1 dfc7a6 59617d 413954 863849 397696 184253 feef98 ff9839 8dd2a2 b799db f7cc60 e9a486 93bfda 729fca 1d3353 c2594d 4f93b7 2f465c b3d5ee 764d55 b67551 1f304e c6d9e7 556991 364969 c3e7ff f5b182 df855f a75940 492331 271e2c 571f28 a94128 503841 dd9956 f5c366 384e76 0e1828 6290a3 b52a3e 5176b1 95c5d5".split()
atlas=np.zeros((512,512,3))
y,x=np.indices((64,64))
for i,hexcode in enumerate(palette):
    u,v=i%8*64,i//8*64
    hue=np.array(list(bytes.fromhex(hexcode)),float)
    pigment=grain[v:v+64,u:u+64]*.17
    if i in (12,13,14,25,26,42):
        pigment+=np.where((y+.7*np.sin(x*.17))%21<2,-18,0)
    if i in (20,21,22,23,37,38):
        pigment+=np.where((y%32<2)|((x+32*(y//32))%64<2),-25,0)
    shade=(y-.42*x)/64
    atlas[v:v+64,u:u+64]=hue+pigment[...,None]-shade[...,None]*np.array([9.,8.,1.])
Image.fromarray(atlas.clip(0,255).astype("uint8")).save(dest.parent/"polar.png")
