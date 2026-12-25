"""Blender 5.2. Build an isolated prototype library. Never modify the open scene."""
import bpy as b, bmesh, math
from math import sin,cos,pi,tau
from mathutils import Vector
from pathlib import Path
base=Path(__file__).resolve().parents[1]
src=base/'Tools'/'source'/'Front.blend'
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
 loft(c,[[p+w*(e*cos(i*tau/n)+j*sin(i*tau/n)) for i in range(n)] for p,w in [(a,r),(d,t if t!=None else r)]])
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
 ob=b.data.objects.new("Study_"+name,me)
 ob["asset"]=name
 sc.collection.objects.link(ob)
 ob.location=(len(objs)%6*10,len(objs)//6*10,0)
 objs.append(ob);meshes.append(me)
 v.clear();f.clear();colors.clear()

# A single silhouette. No badges, bumps or runes.
for i,c in enumerate(["fffaff","94ceed","9ccc71","ffd051","ac71f2","e9a486"]):
 ball(c,0,0,0,.222,.219,.226,10)
 save("orb"+str(i))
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
save("pad")
for j in [-1,1]:
 box("575872",j*.71,.23,0,.64,.46,.74,.08)
 cap(j*.71,.47,0,.64,.69,.14)
 link(D,(j*.71,.46,0),(j*.33,3.98,0),.18)
 link(D,(j*.66,.93,0),(-j*.46,3.45,0),.1)
box(T,0,4.2,0,1.46,.63,.88,.04)
link(Y,(0,4.78,-.2),(0,4.78,.2),.49,n=12)
box(T,0,4.67,.26,.77,.48,.17)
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
save("plow")
# Three cartoon silhouettes from the size sheet.
def emblem(x,y,z,r):
 for i in range(6):
  a=tau*i/6
  def pt(u,v):return (x,y+r*(u*cos(a)+v*sin(a)),z+r*(u*sin(a)-v*cos(a)))
  link(S,pt(0,0),pt(1,0),r*.084)
  for s in (-1,1):link(S,pt(.53,0),pt(.78,.25*s),r*.066)
for i in range(3):
 w=[.18,.21,.3][i];h=[.16,.19,.26][i];length=[.4,.62,.65][i]
 box(B,0,0,0,w,h,length,.036)
 link(D,(0,0,-length*.5),(0,0,-length*.5-.064),w*.56)
 link("d9cdc0",(0,0,-length*.5-.061),(0,0,-length*.5-.2),w*.54)
 link(K,(0,0,-length*.5-.2),(0,0,-length*.5-.205),w*.34)
 for s in (-1,1):emblem(s*(w*.5+.002),0,.041,h*.32)
 if i<2:
  box(K,0,h*.5+.016,.02,.08,.04,.16)
  link(K,(0,-.06,.08),(0,-.264,.162),.068,.074)
  box("58607b",0,-.174,-.113,.097,.225,.177)
  for j in [-1,1]:
   for k in [-1,1]:ball(S,0,-.194+j*.038,-.113+k*.035,.184,.076,.076)
  box("f68032",0,-.116,0,.056,.055,.034)
 if i==1:
  box(Y,0,.071,.292,.215,.062,.067)
  for y in [-.06,.064]:link(K,(0,y,.27),(0,.074,.546),.033)
  link(K,(0,.074,.546),(0,-.118,.546),.039)
  link(K,(0,-.118,.546),(0,-.06,.27),.032)
  for s in [-1,1]:
   box("ded3ca",s*.105,-.07,-.126,.04,.087,.215)
   for z in [-.45,-.389]:
    for y in [-.035,.035]:box(K,s*.109,y,z,.02,.038,.036)
 if i==2:
  link(Y,(0,0,.29),(0,0,.62),.169,n=10)
  link(K,(0,0,.59),(0,0,.65),.176,n=10)
  for s in [-1,1]:
   emblem(s*.172,0,.45,.086)
   link(D,(0,.123,s*.21),(0,.249,s*.115),.04)
   box("b0a7a1",s*.15,-.105,s*.17,.045,.112,.116)
  link(K,(0,.249,-.115),(0,.249,.115),.042)
  box(K,0,-.213,.022,.13,.16,.41)
  box("f68032",0,-.212,.022,.139,.067,.135)
  link(K,(0,-.235,.19),(0,-.235,.48),.04)
  link(K,(0,-.235,.48),(0,-.136,.48),.04)
 save(["mini","standard","heavy"][i])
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