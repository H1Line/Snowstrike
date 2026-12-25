"""Blender 5.2. Build an isolated prototype library. Never modify the open scene."""
import bpy as b, bmesh, math
from math import sin,cos,pi,tau
from mathutils import Vector
from pathlib import Path
base=Path(__file__).resolve().parents[1]
src=base/'Tools'/'source'/'Front.blend'
import sys
sys.path.insert(0,str(base/"Tools"))
from finish_mesh import unwrap
sc=b.data.scenes.new("Snowstrike reference studies")
mat=b.data.materials.new("Winter paint")
mat.use_nodes=True
nodes=mat.node_tree.nodes
paint=nodes.new("ShaderNodeVertexColor")
paint.layer_name="Paint"
bs=next(n for n in nodes if n.type=="BSDF_PRINCIPLED")
mat.node_tree.links.new(paint.outputs[0],bs.inputs["Base Color"])
bs.inputs["Roughness"].default_value=.84
S="f1f3ff";D="343648";B="4163aa";Y="f9b832";T="5e92bb";K="303044";W="965e47";H="674336";R="ce4942";A="abb4c9";L="ffdc82";G="417580";I="a7d6ff"
objs=[];meshes=[];v=[];f=[];colors=[]
def paint_color(h):
 return tuple(((n/255+.055)/1.055)**2.4 for n in bytes.fromhex(h))+(1.,)
def loft(c,rows):
 n=len(rows[0]);i=len(v);old=len(f)
 for row in rows:v.extend((x,-z,y) for x,y,z in row)
 f.append(tuple(range(i,i+n)))
 for row in rows[1:]:
  for j in range(n):
   a=i+j;k=i+(j+1)%n;f.append((a,k,k+n,a+n))
  i+=n
 f.append(tuple(reversed(range(i,i+n))))
 colors.extend([paint_color(c)]*(len(f)-old))
def box(c,x,y,z,w,h,d,r=.02):
 r=min(r,w*.25,h*.25,d*.25)
 def row(a,b,t):
  return [(x+u,y+t,z+q) for u,q in [(-a+r,-b),(a-r,-b),(a,-b+r),(a,b-r),(a-r,b),(-a+r,b),(-a,b-r),(-a,-b+r)]]
 loft(c,[row(w/2-k,d/2-k,t) for t,k in [(-h/2,r*.65),(-h/2+r,0),(h/2-r,0),(h/2,r*.65)]])
def link(c,a,b_,r,t=None,n=8):
 a=Vector(a);d=Vector(b_)
 e=(d-a).orthogonal().normalized();j=(d-a).cross(e).normalized()
 t=r if t is None else t
 rows=[(a,r),(d,t)]
 if min(r,t)>.052 and (a-d).length>.084 and n>=8:
  cut=min(.025,min(r,t)*.115,(a-d).length*.12)
  offset=(d-a).normalized()*cut
  rows=[(a,r-cut),(a+offset,r),(d-offset,t),(d,t-cut)]
 loft(c,[[p+w*(e*cos(i*tau/n)+j*sin(i*tau/n)) for i in range(n)] for p,w in rows])
def ball(c,x,y,z,w,h=None,d=None,n=9):
 loft(c,[[(x+w*cos(a)*sin(i*tau/n+j*.31)/2,y+(h or w)*sin(a)/2,z+(d or w)*cos(a)*cos(i*tau/n+j*.31)/2) for i in range(n)] for j,a in enumerate([-1.42,-.84,-.32,.21,.76,1.42])])
def cap(x,y,z,w,d,h):
 box(S,x,y,z,w,h,d,h*.23)
 for j in [-1,0,1]:ball(S,x+w*.29*j,y+h*.24,z,w*.42,h*(1.12 if j else .78),d*.97)
def save(name):
 me=b.data.meshes.new("Study_"+name)
 me.from_pydata(v,[],f)
 bm=bmesh.new();bm.from_mesh(me);bmesh.ops.recalc_face_normals(bm,faces=list(bm.faces));bm.to_mesh(me);bm.free()
 me.materials.append(mat)
 layer=me.color_attributes.new(name="Paint",type="FLOAT_COLOR",domain="CORNER")
 for poly,c in zip(me.polygons,colors):
  for i in poly.loop_indices:layer.data[i].color=c
 unwrap(me,name,[bytes(round(255*min(1,max(0,1.055*q**(1/2.4)-.055))) for q in c[:3]).hex() for c in colors])
 ob=b.data.objects.new("Study_"+name,me)
 ob["asset"]=name
 sc.collection.objects.link(ob)
 ob.location=(len(objs)%6*10,len(objs)//6*10,0)
 objs.append(ob);meshes.append(me)
 v.clear();f.clear();colors.clear()

# Shared, smooth 22 cm silhouette. Keep the vertex paint and the snow tile
# continuous across the UV seams, including the contact patch in the mitten.
for i,c in enumerate(["fffaff","94ceed","9ccc71","ffd051","ac71f2","e9a486"]):
 name="orb"+str(i)
 me=b.data.meshes.new("Study_"+name)
 bm=bmesh.new()
 bm.loops.layers.uv.new("Snow")
 bmesh.ops.create_icosphere(bm,subdivisions=4,radius=1.,calc_uvs=True)
 for vert in bm.verts:
  x,y,z=vert.co
  vert.co=(.111*x,.113*y,.1095*z)
 for face in bm.faces:face.smooth=True
 bm.to_mesh(me)
 bm.free()
 me.materials.append(mat)
 layer=me.color_attributes.new(name="Paint",type="FLOAT_COLOR",domain="CORNER")
 finish=me.uv_layers.new(name="Surface")
 color=paint_color(c)
 for loop in me.loops:
  layer.data[loop.index].color=color
  finish.data[loop.index].uv=(.5/8,.66)
 ob=b.data.objects.new("Study_"+name,me)
 ob["asset"]=name
 sc.collection.objects.link(ob)
 ob.location=(i*10,0,0)
 objs.append(ob);meshes.append(me)
# Hidden cache. All types share the same exterior.
for x,z,w,h in [(0,.05,1.72,1.58),(-.34,-.03,1.23,1.1),(.38,.09,1.22,1.12)]:
 ball(S,x,.02,z,w,h,w*.85)
for i in range(10):
 a=tau*i/10
 ball(S,.82*cos(a),.04,.59*sin(a),.38+.09*sin(i),.34+.1*cos(i),.43)
for j in range(7):
 a=pi*j/7;k=a+pi/7
 link(H,(.174*cos(a),.73+.2*sin(a),0),(.174*cos(k),.73+.2*sin(k),0),.043)
box(R,-.38,.29,.55,.27,.19,.15,.035)
link(B,(.41,.4,.32),(.47,.47,.47),.147)
link(D,(.47,.47,.47),(.48,.48,.49),.116)
save("drift")
# Crate, tree and three-tier fir.
for i in range(3):box(W,0,.22+i*.34,0,1.08,.332,1.08)
for s in (-1,1):
 for t in (-1,1):
  box(H,s*.51,.56,t*.51,.13,1.1,.13)
  for y in [.12,1.]:box("603e48",s*.535,y,t*.535,.15,.14,.15)
 for y in [.12,1.]:box(H,s*.55,y,0,.08,.105,1.12)
cap(0,1.146,0,1.13,1.13,.14)
save("crate")
link(W,(0,0,0),(0,2.1,0),.34,.19)
for s in (-1,1):
 for y,k in [(1.26,1.36),(1.96,.79)]:
  end=(s*k,y+.84,.13*s)
  link(W,(0,y,0),end,.185,.095)
  link(W,(s*k*.65,y+.53,.07*s),(s*k*.74,y+1.01,.07*s),.114,.07)
  ball(S,*[s*k,y+.94,.13*s],.32,.17,.27)
  ball(S,s*k*.74,y+1.04,.07*s,.24,.14,.21)
  link(S,(s*k*.37,y+.52,0),(s*k*.74,y+.78,.08*s),.084)
ball(S,0,.03,0,1.38,.45,.95)
save("tree")
link(W,(0,0,0),(0,1.3,0),.36,.27)
for y,r in [(.53,1.5),(1.38,1.21),(2.24,.86)]:
 link(G,(0,y,0),(0,y+1.41,0),r,.05,10)
 link(S,(0,y+.28,0),(0,y+1.5,0),r*.92,.05,10)
 if y<2:
  for i in range(10):
   a=tau*i/10
   ball(S,.73*r*cos(a),y+.32,.73*r*sin(a),.54*r,.28,.54*r)
ball(S,0,.02,0,1.55,.42,1.17)
save("fir")
# Device studies.
link(D,(0,0,0),(0,.2,0),1.19,1.05,12)
link(B,(0,.2,0),(0,.27,0),1.02,.96,12)
for i in range(4):
 a=i*pi/2
 box(Y,1.05*cos(a),.11,1.05*sin(a),.31,.21,.31)
 ball(S,1.16*cos(a),.01,1.16*sin(a),.4,.15,.36)
for z in [-.2,.17]:
 for j in [-1,1]:link(S,(0,.276,z-.15),(j*.39,.276,z+.13),.054)
for i in range(8):
 a=tau*(i+.5)/8
 link("7088a1",(cos(a)*1.065,.13,sin(a)*1.065),(cos(a)*1.065,.236,sin(a)*1.065),.076,.054)
save("pad")
for j in [-1,1]:
 box("575872",j*.71,.23,0,.64,.46,.74,.08)
 cap(j*.71,.47,0,.64,.69,.14)
 link(D,(j*.71,.46,0),(j*.33,3.98,0),.18)
 link(D,(j*.66,.93,0),(-j*.46,3.45,0),.1)
box(T,0,4.2,0,1.46,.63,.88,.04)
link(Y,(0,4.78,-.2),(0,4.78,.2),.49,n=12)
box(T,0,4.67,.26,.77,.48,.17)
for s in [-1,1]:
 link(K,(0,4.78,s*.21),(0,4.78,s*.29),.165)
 link(A,(0,4.78,s*.29),(0,4.78,s*.32),.077, n=6)
save("post")
# Cart, front faces positive Z.
box(B,0,.82,0,1.7,.74,2.2,.14)
box(D,0,1.67,-.1,1.47,1.4,1.49,.12)
for j in (-1,1):box(D,j*.689,1.85,.669,.097,.92,.07)
box("8eb5df",0,1.84,-.1,1.51,.79,1.52,.11)
cap(0,2.4,-.1,1.51,1.49,.19)
link(Y,(0,2.5,-.1),(0,2.7,-.1),.18,.16)
for j in [-1,1]:
 box(D,j*.8,.43,0,.46,.86,2.52,.11)
 for z in [-.76,0,.76]:link("67657e",(j*1.03,.43,z),(j*1.08,.43,z),.31)
 box(D,j*.92,1.88,.36,.25,.35,.21)
 link(D,(j*.48,1.22,.65),(j*.48,1.22,.87),.22)
 link(L,(j*.48,1.22,.87),(j*.48,1.22,.9),.16)
box(Y,0,.51,1.28,2.36,1.,.34,.09)
for i in [-1,0,1]:ball(S,i*.55,.08,1.49,1.,.63-.23*abs(i),.78)
for s in [-1,1]:
 for k in range(10):box(K,s*.82,.087,k*.246-1.11,.503,.133,.119,.017)
 for z in [-.76,0,.76]:link(A,(s*1.081,.43,z),(s*1.1,.43,z),.14)
 box("61768d",s*.7,1.88,.69,.07,.87,.09)
box(D,0,.17,1.465,2.38,.118,.083)
save("plow")
# Three cartoon silhouettes from the size sheet.
def emblem(x,y,z,r):
 for i in range(6):
  a=tau*i/6
  def pt(u,v):return (x,y+r*(u*cos(a)+v*sin(a)),z+r*(u*sin(a)-v*cos(a)))
  link(S,pt(0,0),pt(1,0),r*.084)
  for s in (-1,1):link(S,pt(.53,0),pt(.78,.25*s),r*.066)
# Open reflex sights. Local Y is the optical axis used in Player/hands.gd.
def receiver(c,w,h,length,y,z):
 # Extruded shoulder, flared grip and tapered nose with support loops.
 shape=[(-.36,-.5),(.36,-.5),(.48,-.38),(.5,-.22),(.5,.2),(.42,.41),(.31,.5),(-.31,.5),(-.42,.41),(-.5,.2),(-.5,-.22),(-.48,-.38)]
 stations=[(-.5,.81,.76,.02),(-.46,.98,.98,0),(-.32,1,1,0),(-.19,1,1,0),(-.085,.94,.9,.03),(.05,1,1,0),(.29,1,1,0),(.41,.96,.93,.01),(.49,.81,.74,.05),(.5,.72,.69,.06)]
 loft(c,[[(u*w*a,y+h*(v*b+d),z+length*t) for u,v in shape] for t,a,b,d in stations])
def reflex(y,z):
 box(K,0,y-.084,z,.161,.044,.126,.012)
 box("55637c",0,y-.066,z,.185,.021,.111,.008)
 for s in (-1,1):
  box(D,s*.091,y-.009,z,.018,.12,.064,.005)
  link(K,(s*.091,y+.048,z),(s*.066,y+.073,z),.015,n=6)
  box("90b5d3",s*.09,y+.006,z+.033,.007,.072,.005)
  link(K,(s*.091,y-.053,z),(s*.113,y-.053,z),.022,n=8)
  box(Y,s*.066,y-.061,z+.055,.014,.006,.003)
 box(K,0,y+.073,z,.149,.019,.064,.006)
 box("51678a",0,y+.082,z,.122,.006,.052)
 box("192237",0,y-.062,z+.054,.065,.016,.018)
 box("df5440",0,y-.058,z+.064,.019,.005,.004)

for name,i in [("mini",0),("standard",1),("heavy",2),("flurry",0),("icicle",1),("snowstorm",2),("lobber",2),("seeker",0)]:
 w=[.18,.21,.30][i];h=[.16,.19,.26][i];length=[.42,.62,.65][i]
 orange="ff7929";chalk="e5eff5";ink="1d2c49";aqua="42c5d8"
 shell={"seeker":"6151b7","mini":"2161af","flurry":"157e99","icicle":"427fc2","standard":"315ab6","snowstorm":"365184","lobber":"355e87","heavy":"244b99"}[name]
 nose=-length*.5
 # Moulded lower receiver, ivory clamshell and raised cheek with stepped vents.
 box(ink,0,-h*.19,0,w*.95,h*.8,length,.043)
 receiver(shell,w,h*.94,length,h*.07,.008)
 receiver(chalk,w+.021,h*.54,length*.46,.24*h,nose*.62)
 box(ink,0,0,nose*.9,w+.014,h*.92,.082,.021)
 box(shell,0,.04*h,-nose*.92,w*.93,h*.88,.119,.024)
 for s in (-1,1):
  x=s*w*.5
  box("193660",x,-h*.055,nose*.48,.019,h*.45,length*.34,.009)
  for j in range(4):
   z=nose*(.71-.157*j)
   link(aqua if j else orange,(x*1.1,-.192*h,z),(x*1.1,h*.111,z-.023),.009,n=6)
  box(chalk,x,.22*h,-nose*.42,.023,h*.53,length*.36,.011)
  box(shell,x+s*.012,.16*h,-nose*.39,.013,h*.51,length*.27,.006)
  emblem(x+s*.022,.16*h,-nose*.39,h*.205)
  link(orange,(x,-.29*h,-nose*.2),(x,-.05*h,-nose*.81),.014,n=6)
  for z in [nose*.83,-nose*.79]:
   link(ink,(x,0,z),(x+s*.018,0,z),.014,n=8)
   link("92a6c3",(x+s*.018,0,z),(x+s*.02,0,z),.008,n=6)
 # Orange safety muzzle, ribbed barrel sleeve, recessed bore.
 for offset,span,r,col in [(0,.089,.59,ink),(.064,.102,.557,chalk),(.119,.021,.573,shell),(.154,.055,.61,orange),(.209,.005,.432,ink),(.214,.002,.327,"0e1828")]:
  link(col,(0,0,nose-offset),(0,0,nose-offset-span),w*r,n=16)
 # Direct mount. The reflex base is recessed into the receiver, with no rails.
 sight_y=[.186,.201,.237][i]
 sight_z=[.061,.079,.095][i]
 reflex(sight_y,sight_z)
 # Trigger guard, sloped grip with a rubber heel and charging lever.
 link(ink,(0,-h*.36,.09),(0,-.26,.158),.064,.076)
 box(orange,0,-.247,.157,.14,.053,.113,.016)
 box(orange,0,-h*.58-.029,.022,.042,.063,.029)
 link(ink,(0,-.185,.12),(0,-.185,-.058),.016)
 link(ink,(0,-.185,-.058),(0,-.062,-.058),.016)
 if i<2:
  z=nose*.62
  box(ink,0,-.168,z,.133,.212,.158,.024)
  box(aqua,0,-.187,z,.142,.144,.146,.021)
  for j in [-1,1]:
   for k in [-1,1]:ball(S,0,-.181+j*.033,z+k*.032,.169,.069,.069)
  box(orange,0,-.269,z,.158,.041,.177,.012)
 if i==1:
  box(orange,0,-.003,.302,.195,.156,.061,.016)
  for y in [-.071,.048]:
   link(shell,(0,y,.303),(0,y-.024,.553),.038,n=8)
  box(ink,0,-.041,.553,.134,.226,.069,.017)
  box(chalk,0,.045,.434,.134,.062,.243,.02)
  box(orange,0,-.043,.59,.117,.208,.032,.011)
 if i==2:
  link(ink,(0,0,.297),(0,0,.588),.166,n=14)
  for j in range(10):
   a=tau*j/10
   x,y=.127*cos(a),.127*sin(a)
   for z in [.377,.49]:ball(S,x,y,z,.114)
  for z,col in [(.295,shell),(.408,aqua),(.547,orange),(.595,ink)]:
   link(col,(0,0,z),(0,0,z+.049),.19,n=16)
  box(shell,0,-.157,-.168,.238,.076,.248,.021)
  for j in range(4):box(ink,0,-.199,-.242+.05*j,.214,.027,.027,.007)
 if name=="seeker":
  # Paired rangefinder housings tucked under the collimator sight line.
  for s in (-1,1):
   x=s*.112
   box(shell,x,.014,-.198,.08,.102,.194,.024)
   link(ink,(x,.014,-.266),(x,.014,-.355),.052,n=10)
   link(aqua,(x,.014,-.348),(x,.014,-.37),.047,n=10)
   link(ink,(x,.014,-.37),(x,.014,-.375),.038,n=10)
   link("93f7ff",(x,.014,-.375),(x,.014,-.379),.023,n=10)
   for j in range(3):box(aqua,x+s*.04,.015,-.156-.035*j,.008,.047,.014)
  box(ink,0,-.013,.219,.125,.095,.044,.012)
  for j in range(3):box(aqua,(j-1)*.031,-.013,.243,.02,.031,.006)
 elif name=="flurry":
  for sign in (-1,1):
   link(D,(sign*.081,-.016,-.16),(sign*.081,-.016,-.371),.045)
   link("7cd8e4",(sign*.081,-.016,-.32),(sign*.081,-.016,-.35),.048)
  box(Y,0,-.074,-.251,.204,.044,.089)
 elif name=="icicle":
  link(T,(0,0,-.48),(0,0,-.695),.105,.068,12)
  for j in range(3):
   z=-.54-j*.054
   link(K,(0,0,z),(0,0,z-.02),.107-j*.009)
  link(K,(0,0,-.695),(0,0,-.708),.056)
 elif name=="snowstorm":
  for s in [-1,1]:
   link(D,(s*.186,0,.13),(s*.186,0,-.302),.092,n=12)
   for z in [-.238,.057]:link(Y,(s*.186,0,z),(s*.186,0,z+.045),.098)
   link(T,(s*.186,0,-.304),(s*.186,0,-.345),.067)
 elif name=="lobber":
  link("d1dee4",(0,0,-.47),(0,0,-.659),.175,.248,12)
  link("dd893c",(0,0,-.626),(0,0,-.672),.252,n=12)
  link(K,(0,0,-.672),(0,0,-.678),.211,n=12)
  link(D,(0,0,-.678),(0,0,-.68),.15,n=12)
 save(name)

# Polar: a long snow launcher, insulated barrel, exposed snow magazine and scope.
def tube(c,y,a,b,r,t=None,n=12):
 link(c,(0,y,a),(0,y,b),r,t,n)
navy="233353";cyan="3bbecb";orange="fa9138";white="dfebf6"
receiver(navy,.207,.19,.68,0,.005)
receiver(B,.222,.16,.28,.018,-.22)
receiver(white,.215,.173,.337,.018,.087)
box(K,0,-.116,-.269,.165,.074,.31,.016)
for j in range(5):box("52637b",0,-.133,-.165-.052*j,.178,.047,.021)
link(K,(0,-.061,.12),(0,-.263,.218),.065,.079)
box(orange,0,-.124,.039,.045,.066,.038)
box(navy,0,-.167,-.037,.162,.209,.151,.02)
for s in (-1,1):
 box(cyan,s*.084,-.175,-.037,.009,.13,.105)
 for j in range(2):ball(S,s*.083,-.142-.062*j,-.037,.032,.06,.062)
 box(B,s*.11,.026,.13,.008,.113,.142)
 emblem(s*.116,.024,.13,.043)
 for j in range(3):box(cyan,s*.112,.027,-.179-.053*j,.006,.077,.022)
tube(K,.01,-.32,-.932,.067)
tube(white,.01,-.368,-.74,.092,.078)
for j in range(4):tube(B,.01,-.41-.082*j,-.442-.082*j,.096-j*.003)
tube(cyan,.01,-.754,-.798,.084)
tube(navy,.01,-.809,-.97,.099,.108)
tube(orange,.01,-.949,-1.003,.111)
tube("101928",.01,-1.003,-1.009,.081)
tube("639fbc",.01,-1.009,-1.011,.057)
box(B,0,.005,.402,.14,.133,.28)
box(white,0,.069,.442,.164,.083,.234)
box(K,0,-.015,.573,.16,.27,.078)
box(orange,0,-.015,.533,.16,.234,.026)
link(K,(.08,.063,.20),(.20,.029,.245),.022)
ball(orange,.207,.027,.25,.078)
for z in (-.148,.127):
 box(K,0,.155,z,.105,.122,.066)
 box("51678a",0,.125,z,.144,.048,.088,.011)
box(K,0,.102,0,.133,.044,.389,.012)
for s in [-1,1]:
 box(orange,s*.072,.101,0,.014,.014,.328,.004)
 box(white,s*.104,.027,-.224,.022,.136,.225,.011)
 for j in range(3):link(navy,(s*.117,-.007,-.172-.046*j),(s*.117,.059,-.19-.046*j),.011,n=6)
box(orange,0,-.245,-.037,.177,.049,.17,.011)
tube(navy,.226,-.205,.23,.073)
tube("4e6284",.226,-.177,-.31,.079,.12)
tube(K,.226,-.308,-.363,.121)
tube(cyan,.226,-.363,-.365,.098)
tube(orange,.226,-.309,-.29,.125)
tube(K,.226,.173,.298,.099)
tube("143357",.226,.298,.302,.084, n=48)
# Machined ocular. The rear seat, bore and flared lip are one continuous hollow
# lathe profile. The optical cut in frost only affects faces before the rear seat.
def eyecup():
 profile=[(.099,.291,K),(.102,.296,"25344b"),(.102,.302,"44546b"),
          (.098,.309,"8394a6"),(.095,.311,"40546e"),(.094,.311,"253049"),
          (.089,.311,"17223b"),(.087,.310,"586881"),(.086,.308,"35465c"),
          (.085,.307,"202940"),(.081,.303,"101928"),(.081,.291,K)]
 n=64
 start=len(v)
 for radius,z,col in profile:
  for j in range(n):
   a=tau*j/n
   v.append((radius*cos(a),-z,.226+radius*sin(a)))
 for k,(_,_,col) in enumerate(profile):
  for j in range(n):
   j1=(j+1)%n
   p=start+k*n;q=start+((k+1)%len(profile))*n
   f.append((p+j,p+j1,q+j1,q+j))
   shade=.73+.27*sin(tau*(j+.5)/n+.48)
   if k in (2,3,7):shade+=.51*max(0.,cos(tau*(j+.5)/n-2.27))**14
   colors.append(tuple(min(1.,x*shade) for x in paint_color(col)[:3])+(1.,))
 # Grip pads, stop screws and the alignment stripe sit outside the clear bore.
 for j in range(32):
  a=tau*(j+.5)/32
  if abs(cos(a))<.38:continue
  start=len(v)
  box("344664",0,.329,.286,.008,.006,.043,.0018)
  for k in range(start,len(v)):
   x,y,t=v[k];t-=.226
   v[k]=(x*cos(a)+t*sin(a),y,.226+t*cos(a)-x*sin(a))
 for a in [pi/4,3*pi/4,5*pi/4,7*pi/4]:
  x=.091*cos(a);y=.226+.091*sin(a)
  link("101928",(x,y,.310),(x,y,.312),.0032,None,10)
  link("687b91",(x,y,.312),(x,y,.3124),.0023,None,6)
  link("17223b",(x,y,.3124),(x,y,.3127),.0013,None,6)
 box(cyan,0,.318,.3113,.003,.006,.0007,.00015)
eyecup()
for side in [-1,1]:
 for x1,x2,r,col in [(.092,.109,.024,navy),(.109,.112,.023,cyan),(.112,.127,.025,K),(.127,.131,.021,"586881")]:
  link(col,(side*x1,.226,.255),(side*x2,.226,.255),r,None,16)
 for i in range(12):
  a=tau*i/12
  link("344664",(side*.113,.226+.025*cos(a),.255+.025*sin(a)),(side*.126,.226+.025*cos(a),.255+.025*sin(a)),.0023,None,5)
tube(cyan,.226,.202,.221,.103)
link(K,(0,.27,0),(0,.342,0),.044)
link(orange,(0,.32,0),(0,.329,0),.046)
for s in [-1,1]:
 for j in range(4):box("96acbe",s*.11,.001,.04+.02*j,.009,.076,.01,.002)
 box("6887aa",s*.081,.005,.432,.012,.048,.155,.004)
for z in [-.127,.116]:
 tube("101928",.226,z,z+.034,.084)
 tube("8c9fb8",.226,z,z+.009,.086)
save("polar")
# Lamp, bench, concrete wall.
link("474a63",(0,0,0),(0,.88,0),.55,.44,4)
link(D,(0,.83,0),(0,3.35,0),.131)
link(D,(0,3.14,0),(0,3.28,0),.48,.48,4)
link(D,(0,4.,0),(0,4.14,0),.63,.63,4)
link(L,(0,3.27,0),(0,4.,0),.45,.56,4)
for j in range(4):
 a=j*pi/2
 link(D,(.451*cos(a),3.22,.451*sin(a)),(.561*cos(a),4.09,.561*sin(a)),.044)
ball(S,0,4.17,0,.98,.46,.98)
save("lamp")
for s in [-1,1]:
 box(D,s*.8,.245,0,.23,.49,.59)
 link(D,(s*.8,.22,.21),(s*.8,1.1,.36),.086)
for j in [0,1]:
 box(W,0,.46,.14-j*.29,2.1,.133,.28)
 box(W,0,.76+j*.26,.267+.05*j,2.06,.24,.14)
 for s in [-1,1]:box(A,s*.8,.76+j*.26,.19+.05*j,.079,.077,.034)
cap(0,.554,0,2.05,.51,.093)
cap(0,1.17,.32,2.05,.16,.081)
save("bench")
for j in [-1,1]:
 for y in [.38,1.1]:box(A,j*.951,y,0,1.876,.703,1.13,.052)
cap(0,1.5,0,3.82,1.14,.167)
save("barrier")
# Flag and spawn beacon.
box(D,0,.19,0,.84,.38,.84,.08)
link(D,(0,.36,0),(0,2.05,0),.062)
link(L,(0,2.,0),(0,2.19,0),.097)
box(R,.48,1.62,0,.92,.562,.038)
for j in [-1,1]:
 link(S,(.49,1.72,.026),(.49+j*.17,1.54,.026),.043)
 box(L,0,.18,j*.42,.29,.12,.04)
ball(S,0,.03,0,1.07,.2,1.07)
save("flag")
for i in range(3):
 a=tau*i/3
 link(D,(.23*cos(a),.58,.23*sin(a)),(.63*cos(a),.11,.63*sin(a)),.12)
 link(Y,(.63*cos(a),.11,.63*sin(a)),(.68*cos(a),.06,.68*sin(a)),.16)
link(D,(0,.44,0),(0,.69,0),.44)
for h in [.72,.93,1.14]:link("70e8ff",(0,h,0),(0,h+.075,0),.365,n=12)
save("beacon")
# Additional studies stay in the review library until level art is approved.
box(A,0,1.31,0,5.86,2.62,5.33,.08)
box("536891",0,.22,0,5.9,.44,5.38)
box("536891",0,2.48,0,6.,.32,5.49)
cap(0,2.71,0,6.,5.46,.19)
box(D,0,1.05,2.68,4.35,2.11,.07)
for j in range(5):box("4e75a2",0,.21+j*.407,2.72,4.12,.39,.082)
box(D,0,2.36,2.79,1.1,.42,.2)
box(L,0,2.36,2.89,.9,.29,.04)
for j in range(3):box(D,2.94,1.44+.12*j,1.55,.04,.08,.54)
save("garage")
for j in [-1,1]:
 for z in [0,-1.15]:
  box("465677",.76*j,1.6,z,.186,3.2,.186)
  ball(S,.76*j,3.21,z,.27,.25,.27)
 link(Y,(.76*j,2.93,0),(.76*j,2.93,-1.15),.085)
 link(Y,(.76*j,2.17,0),(.76*j,.17,3.2),.15)
 link(Y,(.76*j,.17,3.2),(.76*j,.17,3.8),.15)
 for i in range(3):box(Y,.76*j,2.52,-.25-i*.29,.09,.75,.09)
for i in range(7):box("4b5977",0,.21+i*.28,-1.12,1.53,.125,.23)
box("506589",0,1.94,-.53,1.56,.18,1.24)
box(S,0,.12,3.49,1.46,.19,.64)
for j in (-1,1):box(Y,j*.73,1.43,-1.15,.122,2.86,.125)
loft(S,[[(x,y+dy,z) for x,dy in [(-.72,0),(.72,0),(.72,.19),(-.72,.19)]] for y,z in [(1.96,0),(0,3.2)]])
save("slide")
for heavy in [False,True]:
 ball(S,0,.43,0,.94,.96,.93)
 ball(S,0,1.09,0,.81,.74,.81)
 link(R,(0,.787,0),(0,.922,0),.44)
 box(R,.248,.72,.387,.154,.32,.107)
 for y in [.34,.589]:ball(K,0,y,.46,.115)
 link("ed8228",(0,1.077,.38),(0,1.077,.598),.071,.015)
 for j in [-1,1]:
  ball(S,j*.126,1.121,.36,.25,.241,.124)
  ball(K,j*.065,1.119,.418,.048,.067,.04)
  link(K,(j*.018,1.199,.422),(j*.218,1.276,.371),.023)
  if not heavy:
   link(H,(j*.35,.56,0),(j*.796,.82,0),.057)
   link(H,(j*.59,.7,0),(j*.62,.894,0),.042)
  else:
   box(I,j*.522,.894,.04,.206,.115,.25)
   link("67728e",(j*.396,.787,0),(j*.612,.498,0),.201)
   link(I,(j*.594,.55,0),(j*.683,.38,0),.173)
   ball(D,j*.69,.315,0,.33)
   box("6288b7",j*.18,1.43,.347,.35,.17,.123)
   box(I,j*.18,1.43,.41,.26,.127,.05)
 ball(B,0,1.28,0,.813,.59,.809)
 link("a5bcec",(0,1.335,0),(0,1.384,0),.409,.389)
 link(D,(0,1.236,0),(0,1.336,0),.434)
 ball("f4d7b0",0,1.605,0,.228)
 save("elite" if heavy else "snowman")
# Snowy gate, booth and watch tower.
for j in (-1,1):
 for y in range(4):box(B if y%3==0 else A,3.25*j,.52+y*1.03,0,2.,1.02,2.9,.085)
 box(D,j*2.35,2.1,0,.44,4.2,3.)
 link(D,(j*2.72,4,0),(j*2.72,6.52,0),.053)
 box(B,j*2.72+.473,6.18,0,.928,.53,.084)
 cap(j*3.54,4.16,0,1.59,2.9,.26)
 box(D,j*3.62,4.54,0,.86,.54,.43)
 box(L,j*3.62,4.54,.22,.676,.386,.073)
box(B,0,4.59,0,5.56,1.3,2.98,.11)
cap(0,5.27,0,5.59,3.,.31)
box("4e72ba",0,4.52,1.61,1.37,1.37,.32,.113)
for i in range(6):
 a=tau*i/6
 link(S,(0,4.52,1.801),(.479*cos(a),4.52+.479*sin(a),1.801),.054)
box(Y,0,3.71,0,4.46,.46,2.97)
for i in range(7):link(D,(-2+i*.61,3.55,1.5),(-1.68+i*.61,3.89,1.5),.136)
save("gate")
for tower in [True,False]:
 y=3.12 if tower else 0
 if tower:
  for j in [-1,1]:
   for k in [-1,1]:
    box("717996",j*1.75,.41,k*1.75,1.,.82,1.,.08)
    cap(j*1.75,.87,k*1.75,.97,.99,.14)
    link(H,(j*1.75,.83,k*1.75),(j*1.43,y,k*1.43),.27)
    link(W,(j*1.69,.99,k*1.69),(-j*1.46,y,k*1.46),.157)
    link(W,(j*1.69,.99,k*1.69),(j*1.46,y,-k*1.46),.157)
 else:
  box("7099c1",0,1.47,0,3.64,1.68,3.52)
  box(R,0,.616,2.08,4.21,.212,.233)
  for k in range(7):link(S,(-1.94+.59*k,.54,2.21),(-1.79+.59*k,.688,2.21),.09)
 for j in [-1,1]:
  for k in [-1,1]:box(D,1.794*j,y+1.43,1.77*k,.261,1.94,.26)
 box(B,0,y+.54,0,4.22,1.066,4.13,.09)
 box("465479",0,y+2.32,0,4.41,.4,4.36,.091)
 cap(0,y+2.536,0,4.5,4.41,.231)
 box(D,0,y+2.98,0,1.18,.766,.52)
 box(L,0,y+2.98,.27,.97,.56,.11)
 if tower:
  box("4e72ba",0,y+.54,2.1,.98,.89,.136)
  for i in range(6):
   a=tau*i/6
   link(S,(0,y+.54,2.183),(.32*cos(a),y+.54+.32*sin(a),2.183),.042)
 if not tower:
  link(D,(1.79,2.33,1.3),(1.79,3.79,1.3),.059)
  box(B,2.27,3.47,1.3,.96,.54,.089)
 save("tower" if tower else "booth")
box(B,0,.55,0,1.76,1.05,1.12,.08)
for s in [-1,1]:
 box(D,0,.575+s*.31,0,1.82,.124,1.176)
 box(D,s*.61,.54,0,.186,1.048,1.2)
 box(Y,s*.61,.746,.611,.241,.319,.094)
 box(H,s*.61,.746,.662,.137,.2,.025)
for j in range(3):
 box(S,(j-1)*.142,.497,.58,.101,.253,.061)
 link(S,((j-1)*.142,.634,.58),((j-1)*.142,.734,.58),.054,.004)
cap(0,1.083,0,1.84,1.16,.135)
save("chest")
# Save only this scene and its referenced data, leaving the artist's scene untouched.
b.data.libraries.write(str(src),{sc},compress=True)
print("Created",len(objs),"models in",src, "faces",sum(len(me.polygons) for me in meshes))
b.data.scenes.remove(sc)
for ob in objs:b.data.objects.remove(ob,do_unlink=True)
for me in meshes:b.data.meshes.remove(me)
b.data.materials.remove(mat)