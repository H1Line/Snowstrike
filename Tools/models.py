"""Build original winter kit. Run with blender -b -t 6 -P Tools/models.py."""
import bpy as b, bmesh, math, random, os, struct, zlib
from mathutils import Vector
from math import sin,cos,pi
from pathlib import Path
base=Path(__file__).resolve().parents[1]
import sys
sys.path.insert(0,str(base/'Tools'))
from finish_mesh import unwrap
environment='--environment' in sys.argv
src=base/'Tools'/'source'
out=base/'Tools'/'out'/'models'
src.mkdir(exist_ok=True)
out.mkdir(parents=True,exist_ok=True)
b.ops.wm.read_factory_settings(use_empty=True)
sc=b.context.scene
random.seed(98)
colors='17223b 344664 586881 9daec0 e6f5ff fff6dc c64540 dc714a 2364a4 4c9fbe 8ed0e3 e8a848 964438 603848 855746 392d46 236462 338978 a5c5e1 6989b5 7d8699 b4b2b1 dfc7a6 59617d 413954 863849 397696 184253 feef98 ff9839 8dd2a2 b799db f7cc60 e9a486 93bfda 729fca 1d3353 c2594d 4f93b7 2f465c b3d5ee 764d55 b67551 1f304e c6d9e7 556991 364969 c3e7ff'.split()
colors.extend("f5b182 df855f a75940 492331 271e2c 571f28 a94128 503841 dd9956 f5c366 384e76 0e1828 6290a3 b52a3e 5176b1 95c5d5".split())
def chunk(t,d):
 return struct.pack('>I',len(d))+t+d+struct.pack('>I',zlib.crc32(t+d))
def pixel(x,y):
 i=(y//16)*8+x//16
 v=colors[i%len(colors)]
 a=random.choice([0,0,0,0,0,-6,5,9,-10])
 if i in (14,13,42,12,25,26):a+=(-21 if y%5==0 else 0)
 if i in (20,21,22,23,37,38):a+=(-25 if (y%8==0 or (x+8*(y//8%2))%16==0) else 0)
 return bytes(max(0,min(255,n+a)) for n in bytes.fromhex(v))
def texture():
 data=b''.join(b'\0'+b''.join(pixel(x,y) for x in range(128)) for y in range(128))
 (src/'polar.png').write_bytes(b'\x89PNG\r\n\x1a\n'+chunk(b'IHDR',struct.pack('>2I5B',128,128,8,2,0,0,0))+chunk(b'IDAT',zlib.compress(data))+chunk(b'IEND',b''))
if not environment:texture()
mat=b.data.materials.new('Polar 98')
mat.use_nodes=True
nodes=mat.node_tree.nodes
if environment:
 color_node=nodes.new('ShaderNodeVertexColor')
 color_node.layer_name="Paint"
 mat.node_tree.links.new(color_node.outputs[0],nodes.get('Principled BSDF').inputs['Base Color'])
else:
 im=nodes.new('ShaderNodeTexImage')
 im.image=b.data.images.load(str(src/'polar.png'))
 im.image.pack()
 im.interpolation='Closest'
 mat.node_tree.links.new(im.outputs[0],nodes.get('Principled BSDF').inputs['Base Color'])
costume_parts=set()
objlist=[]
library={}
V=[];F=[];M=[]
def coord(p):return (p[0],-p[2],p[1])
def rings(rows,c):
 n=len(rows[0]);i=len(V)
 for row in rows:
  V.extend(map(coord,row))
 F.append(tuple(range(i,i+n)))
 for row in rows[1:]:
  for j in range(n):
   a=i+j;d=i+(j+1)%n
   F.append((a,d,d+n,a+n))
  i+=n
 F.append(tuple(reversed(range(i,i+n))))
 M.extend([c]*(len(F)-len(M)))
def box(c,x,y,z,w,h,d,r=0,rot=0):
 if environment and min(w,h,d)>.18:r=max(r,min(.077,min(w,h,d)*.145))
 pts=[(-w/2,-d/2),(w/2,-d/2),(w/2,d/2),(-w/2,d/2)]
 if r:
  r=min(w*.44,d*.44,r)
  pts=[(-w/2+r,-d/2),(w/2-r,-d/2),(w/2,-d/2+r),(w/2,d/2-r),(w/2-r,d/2),(-w/2+r,d/2),(-w/2,d/2-r),(-w/2,-d/2+r)]
 bevel=min(.055,h*.18,r*.53)
 rows=[(-h/2,0),(h/2,0)] if not environment or bevel<.018 else [(-h/2,bevel),(-h/2+bevel,0),(h/2-bevel,0),(h/2,bevel)]
 rings([[(x+u*(1-2*q/w),y+t*cos(rot)-v*(1-2*q/d)*sin(rot),z+v*(1-2*q/d)*cos(rot)+t*sin(rot)) for u,v in pts] for t,q in rows],c)
def tube(c,x,y,z,w,h,d,n=10,t=1,axis='y'):
 def p(a,b,g):
  if axis=='z':return (x+a,y+g,z+b)
  if axis=='x':return (x+b,y+a,z+g)
  return (x+a,y+b,z+g)
 rings([[p(cos(i*pi*2/n)*w*s/2,j*h/2,sin(i*pi*2/n)*d*s/2) for i in range(n)] for s,j in [(1,-1),(t,1)]],c)
def ball(c,x,y,z,w,h=None,d=None,n=10):
 rings([[(x+w/2*cos(a)*sin(i*pi*2/n),y+(h or w)/2*sin(a),z+(d or w)/2*cos(a)*cos(i*pi*2/n)) for i in range(n)] for a in [-1.4,-.78,-.29,.29,.78,1.4]],c)
def part(name,p=(0,0,0)):
 me=b.data.meshes.new(name)
 pivot=Vector(coord(p))
 me.from_pydata([Vector(v)-pivot for v in V],[],F)
 bm=bmesh.new();bm.from_mesh(me);bmesh.ops.recalc_face_normals(bm,faces=list(bm.faces));bm.to_mesh(me);bm.free()
 me.materials.append(mat)
 uv=me.uv_layers.new()
 for f,c in zip(me.polygons,M):
  inds=f.loop_indices
  a,b1=sorted(range(3),key=lambda j:abs(f.normal[j]))[:2]
  for k in (a,b1):
   vals=[me.vertices[me.loops[l].vertex_index].co[k] for l in inds]
   mi=min(vals);w=max(.001,max(vals)-mi)
   for l,v in zip(inds,vals):
    q=(1+(v-mi)*14/w)/128
    if k==a:uv.data[l].uv.x=(c%8)/8+q
    else:uv.data[l].uv.y=1-(c//8)/8-q
 # Smoothed directions for the ink pass, independent of hard face normals.
 if name in costume_parts:
  me.update()
  hull=me.uv_layers.new(name='Ink')
  for l in me.loops:
   x,z,y=me.vertices[l.vertex_index].normal
   hull.data[l.index].uv=(.5+math.atan2(-z,x)/(2*pi),.5-math.asin(max(-1,min(1,y)))/pi)
 if environment:
  layer=me.color_attributes.new(name="Paint",type="BYTE_COLOR",domain="CORNER")
  for face,c in zip(me.polygons,M):
   tint=tuple(i/255 for i in bytes.fromhex(colors[c]))+(1.,)
   for li in face.loop_indices:layer.data[li].color_srgb=tint
  unwrap(me,name,[colors[i] for i in M])
  bm=bmesh.new()
  bm.from_mesh(me)
  bmesh.ops.triangulate(bm,faces=list(bm.faces))
  bm.to_mesh(me)
  bm.free()
 ob=b.data.objects.new(name,me);sc.collection.objects.link(ob)
 ob.location=pivot
 objlist.append(ob)
 V.clear();F.clear();M.clear()
 return ob
def animate(ob,name,poses,dt):
 orig=ob.location.copy()
 for j,(rx,rz,y,z) in enumerate(poses):
  ob.rotation_euler=(rx,0,rz)
  ob.location=orig+Vector((0,-z,y))
  for path in ('rotation_euler','location'):ob.keyframe_insert(data_path=path,frame=j*dt)
 act=ob.animation_data.action
 act.name=ob.name+'_'+name
 ob.animation_data.action=None
 tr=ob.animation_data.nla_tracks.new()
 tr.name=name
 tr.strips.new(name,0,act)
 tr.mute=True
 ob.rotation_euler=(0,0,0);ob.location=orig
def save(name):
 if V:part(name)
 b.ops.object.select_all(action='DESELECT')
 for o in objlist:o.select_set(True)
 b.context.view_layer.objects.active=objlist[0]
 b.ops.export_scene.gltf(filepath=str(out/(name+'.glb')),use_selection=True,export_format='GLB',export_yup=True,export_animations=True,export_animation_mode='NLA_TRACKS',export_force_sampling=True,export_tangents=environment)
 library[name]=objlist[:]
 for o in objlist:o.hide_set(True);o.hide_render=True
 objlist.clear()
# Y-up cross sections and tapered links for tailoring and fingers.
def loft(c,sections,n=12):
 rings([[(x+w*.5*sin((i+.5)*pi*2/n),y,z+d*.5*cos((i+.5)*pi*2/n)) for i in range(n)] for x,y,z,w,d in sections],c)
def link(c,a,b,r1,r2=None,n=8):
 a,b=Vector(a),Vector(b)
 normal=(b-a).normalized()
 x=normal.orthogonal().normalized()
 y=normal.cross(x)
 rings([[tuple(p+r*(x*cos(2*pi*i/n)+y*sin(2*pi*i/n))) for i in range(n)] for p,r in [(a,r1),(b,r2 if r2!=None else r1)]],c)
if not environment:exec((base/'Tools'/'wardrobe.py').read_text(encoding='utf-8'),globals())
for i,c in enumerate([4,34,30,32,31,33]):
 ball(c,0,0,0,.222,.219,.226,n=12)
 for j in range(6):
  a=j*2.399;y=.062*sin(j*3.7);r=math.sqrt(.101**2-y*y)
  ball(4 if i==0 else c,r*cos(a),y,r*sin(a),.024,n=6)
 save('orb'+str(i))
# Anonymous snowdrift. Its contents are rolled only on pickup.
for x,z,w,h in [(-.42,.12,1.49,.62),(.38,.118,1.63,.43),(.012,-.2,1.42,.8),(-.78,-.19,.88,.37),(.84,-.16,.83,.31)]:
 ball(44,x,.019,z,w,h*1.52,w*.836)
 ball(4,x,.132,z,w*.948,h*1.48,w*.792)
save('drift')
for i,(c,l,w) in enumerate([(7,.44,.19),(9,.64,.235),(30,.52,.163),(11,.587,.314),(34,.86,.161),(6,.72,.345),(31,.512,.35)]):
 box(1,0,0,0,w,.174,l,.042)
 box(c,0,.037,.025,w+.014,.119,l*.69,.037)
 box(0,0,-.112,.078,.112,.22,.134,.015,-.24)
 for j in range(4):box(0,0,.046,.165-.043*j,w+.022,.056,.021,.005)
 for j in [-1,1]:
  box(4,j*w*.502,.064,-.096,.019,.036,.108)
 for j in ([-1,1] if i==3 else [0]):
  r=w*[.8,.74,.72,.43,.65,.87,1.13][i]
  x=j*w*.235
  for k,h,f in [(0,.25,1),(c,.111,1.16),(5,.045,1.2),(1,.05,.92)]:
   z={0:0,c:-.104,5:-.163,1:-.195}[k]
   tube(k,x,.032,-l/2+z,r*f,h,r*f,10,1,'z')
  tube(10,x,.032,-l/2-.224,r*.65,.014,r*.65,10,1,'z')
 if i in [0,2,3]:
  ball(4,0,.125,0,w*.82)
  tube(0,0,.113,0,w*.95,.058,w*.95)
 # Open frames keep the playfield visible when the camera lines up.
 if i==4:
  box(0,0,.111,0,.076,.064,.125,.01)
  for k,r,z,depth in [(0,.071,0,.164),(9,.079,-.083,.044),(0,.081,.082,.046),(10,.072,.107,.008)]:
   for j in range(12):
    rings([[(rad*cos(a),.18+rad*sin(a),d) for rad,a in
            [(.059,j*pi/6),(r,j*pi/6),(r,(j+1)*pi/6),(.059,(j+1)*pi/6)]]
           for d in (z-depth/2,z+depth/2)],k)
 if i==1:
  box(0,0,.115,.013,.157,.049,.136,.014)
  box(0,0,.224,.013,.157,.018,.062,.009)
  for side in (-1,1):
   box(0,.069*side,.177,.013,.019,.088,.062,.007)
   box(10,.059*side,.177,.043,.004,.077,.005)
 if i in (5,6):
  for j in [-1,1]:tube(c,j*.178,.109,.05,.154,.375,.154,10,1,'z')
  for j in range(3):tube(0,0,.04,-.262+j*.065,.416,.025,.419,10,1,'z')
  if i==6:ball(4,0,.215,-.04,.277)
 o=part('Scoop')
 for name,y,z,r,dt in [('use',.028,.06,-.11,2+i%3),('swap',-.24,.11,.44,4),('refill',-.11,.07,.55,7)]:
  animate(o,name,[(0,0,0,0),(r,0,y,z),(0,0,0,0)],dt)
 save('gear'+str(i))
for i,c in enumerate([4,34]):
 ball(c,0,.49,0,1.05)
 ball(c,0,1.09,0,.79)
 ball(c,0,1.56,0,.62)
 tube(6,0,1.33,0,.73,.147,.74)
 box(7,.17,1.174,-.34,.173,.35,.08)
 for j in [-1,1]:
  ball(0,j*.111,1.63,-.273,.064)
  tube(14,j*.5,1.08,0,.071,.42,.072,6,1,'x')
  ball(6,j*.732,1.08,0,.153)
 tube(29,0,1.54,-.411,.012,.34,.012,8,11,'z')
 tube(1,0,1.811,0,.65,.071,.65)
 tube(1,0,1.967,0,.423,.271,.423,9,1.24)
 for y in [.65,.89,1.1]:ball(0,0,y,-.46,.065)
 save(['snowman','frozen'][i])
tube(13,0,1,0,.34,2,.34,7)
for j in range(4):
 y=1.5+j*.88;w=3.12-j*.52
 tube(16 if j%2==0 else 27,0,y,0,w,1.87,w,9,.07)
 tube(40 if j%2==0 else 4,0,y+.275,0,w*.826,1.55,w*.826,9,.039)
save('pine')
for i,c in enumerate([25,26]):
 box(c,0,1.31,0,5.9,2.62,5.4)
 box(4,0,2.694,0,6.08,.22,5.59)
 for j in [-1,1]:
  box(1,0,1.195,j*2.7,5.4,2.39,.06)
  for k in [-1,1]:
   box(c+12,1.28*k,1.19,j*2.75,2.515,2.205,.07)
   for y in [.36,.58,.8,1,1.22,1.44,1.66,1.88]:box(c,k*1.28,y,j*2.79,2.5,.04,.05)
   box(0,.207*k,1.109,j*2.827,.162,.065,.044)
  box(28,0,2.479,j*2.76,.49,.136,.14)
 save('garage'+str(i))
 box(20+i,0,6,0,11.98,12,5)
 for x in [-5.98,-2.97,0,2.97,5.98]:box(23,x,6,0,.064,12,5.04)
 for level in range(4):box(23,0,1.022+2.64*level,0,12,.048,5.04)
 box(23,0,.57,0,12.1,1.14,5.2)
 box(1,0,11.86,0,12.35,.295,5.32)
 box(4,0,12.1,0,12.42,.25,5.36)
 box(23,2,12.64,0,1.32,1.21,1.37)
 for j in [-1,1]:
  for n in range(4):
   y=2.1+n*2.64
   for k in range(6):
    x=k*1.975-4.94
    box(1,x,y,j*2.52,1.39,1.718,.122)
    col=random.choice([28,11,45,43,43,43,29,43,23,43])
    box(col,x,y,j*2.594,1.16,1.462,.063)
    box(1,x-.228,y,j*2.637,.073,1.538,.039)
    box(1,x,y+.31,j*2.637,1.25,.072,.036)
    box(4,x,y-.856,j*2.62,1.53,.115,.335)
    if k==1 or k==4:
     box(c,x,y-.51,j*2.96,1.89,.781,.862)
     box(4,x,y-.095,j*2.96,1.955,.082,.92)
  for x in [-5.66,5.66]:
   tube(1,x,5.94,2.61*j,.154,11.86,.154,8)
   for floor in range(4):tube(2,x,1.32+2.64*floor,2.61*j,.224,.103,.224,8)
  box(1,0,1.47,2.81*j,2.11,2.94,.23,.055)
  for sign in [-1,1]:
   box(25,sign*.453,1.31,2.96*j,.87,2.55,.09)
   box(28,sign*.453,1.81,3.012*j,.62,.91,.03)
  box(1,0,2.97,3.3*j,2.8,.18,1.7)
  box(4,0,3.116,3.3*j,2.88,.15,1.8)
 save('flats'+str(i))
 box(c,0,.51,0,1.53,1.015,1.22,.114)
 box(0,0,.914,0,1.67,.185,1.33,.102)
 box(4,0,1.061,0,1.54,.166,1.18,.109)
 for j in [-1,1]:
  box(5,0,.523,j*.616,.652,.121,.046)
  box(5,0,.523,j*.616,.122,.636,.046)
 save('supply'+str(i))
 box(c,0,.85,0,1.15,1.7,.164)
 for k in [-1,1]:
  box(4,0,.902,k*.093,.743,.103,.043)
  box(4,.26*(1-2*i),1.04,k*.093,.12,.348,.043)
 save('sign'+str(i))
for j in [-1,1]:
 box(1,j*.827,.272,0,.118,.534,.52)
 box(1,j*.827,.653,.23,.106,.69,.122)
for j in range(3):box(42,0,.505,-.226+j*.218,2.12,.121,.194)
for j in range(2):box(14,0,.762+.214*j,.273,2.12,.169,.124)
box(4,0,.599,0,2.136,.09,.579)
box(4,0,1.085,.27,2.135,.078,.199)
save('bench')
for j in range(15):
 box(14,j*.265-1.855,.734,0,.207,1.46,.144)
 box(4,j*.265-1.855,1.47,0,.216,.127,.195)
for y in [.33,1.155]:box(13,0,y,0,4,.119,.207)
save('fence')
box(14,0,.593,0,1.19,1.186,1.19,.04)
for j in [-1,1]:
 for k in [-1,1]:
  box(42,j*.475,.593,0,.128,1.189,1.244)
  box(13,0,.58+k*.425,j*.626,1.242,.119,.084)
box(4,0,1.221,0,1.262,.12,1.282,.08)
save('crate')
for j in range(3):
 for k in [-1,1]:box(40 if j%2==0 else 44,k*.94,.26+.5*j,0,1.865,.49,1.14,.085)
box(4,0,1.525,0,3.8,.15,1.18,.089)
save('cover')
tube(1,0,.43,0,.391,.861,.391,8,.74)
tube(0,0,2.46,0,.149,4.92,.149)
tube(1,0,4.55,0,.27,.39,.27,6,2.92)
tube(28,0,5,0,.781,.62,.781,6,.86)
tube(0,0,5.43,0,.896,.239,.896,6,.124)
tube(4,0,5.51,0,.808,.216,.808,6,.128)
save('lamp')
for j in [-1,1]:
 for k in [-1,1]:
  tube(7,j*.86,1.495,k*.86,.126,2.99,.126)
 box(9,j*.884,2,0,.11,.696,1.74)
box(11,0,1.71,0,1.94,.18,1.94)
tube(6,0,3.217,0,3.26,1.17,3.26,4,.036)
tube(4,0,3.398,0,2.78,1.019,2.78,4,.075)
save('playhouse')
box(23,0,1.82,0,6,3.64,5)
for j in [-1,1]:
 box(7,0,2.513,j*2.52,6,.704,.08)
 for x in [-2,0,2]:
  box(0,x,2,j*2.56,1.683,1.301,.084)
  box(10,x,2,j*2.61,1.384,1.12,.045)
box(4,0,3.69,0,6.3,.227,5.28)
save('lab')
tube(44,0,2.7,0,5.6,5.4,5.6,12,.87)
for j in range(12):
 a=j*pi/6
 box(4,2.19*cos(a),5.622,2.19*sin(a),.795,.857,.814)
tube(35,0,4.69,0,5.19,.351,5.19,12)
save('tower')
exec((base/'Tools'/'yard.py').read_text(encoding='utf-8'),globals())
# Lay out an editable kit and a catalogue view
for i,(key,group) in enumerate(library.items()):
 for o in group:
  o.hide_set(False);o.hide_render=False
  o.location+=Vector(((i%7)*15,(i//7)*11,0))
if environment:
 b.context.preferences.filepaths.save_version=0
 b.ops.wm.save_as_mainfile(filepath=str(src/'Courtyard.blend'),compress=True)
 print('COURTYARD',len(library))
else:b.ops.wm.save_as_mainfile(filepath=str(src/'WinterKit.blend'))
if not environment:
 for i,(key,group) in enumerate(library.items()):
  for o in group:
   o.location-=Vector(((i%7)*15,(i//7)*11,0));o.hide_render=True
 for o in library['skater']:
  o.hide_render=False
 sc.world=b.data.worlds.new("Winter")
 sc.world.use_nodes=True;sc.world.node_tree.nodes.get('Background').inputs[0].default_value=(.23,.34,.54,1)
 b.ops.object.light_add(type='SUN',location=(0,0,5))
 b.context.object.data.energy=2.35
 b.context.object.rotation_euler=(-.59,.48,-.4)
 b.ops.object.camera_add(location=(3.8,12,2.1))
 cam=b.context.object
 cam.rotation_euler=(Vector((0,0,1.0))-cam.location).to_track_quat('-Z','Y').to_euler()
 sc.camera=cam;cam.data.type='ORTHO';cam.data.ortho_scale=2.49
 sc.render.engine='CYCLES';sc.cycles.samples=6;sc.cycles.use_denoising=True
 sc.render.resolution_x=760;sc.render.resolution_y=760;sc.render.resolution_percentage=100
 sc.render.filepath=str(src/'preview.png')
 b.ops.render.render(write_still=True)
