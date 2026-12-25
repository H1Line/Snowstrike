"""Generate the editable scene from the Blender module catalogue. No runtime generation."""
import json, math, sys, random
from pathlib import Path
from math import sin, cos, pi, atan2, hypot
from collections import Counter
root=Path(__file__).resolve().parents[1]
dst=root/'Maps/District'
library=json.loads((root/'Tools/out/district/bodies.json').read_text())
random.seed(1998)
def num(x):return str(round(x,5) if abs(x)>.00001 else 0)
def v(*xyz):return 'Vector3('+', '.join(map(num,xyz))+')'
def ext(t,p,i):return f'[ext_resource type="{t}" path="res://{p}" id="{i}"]'
def res(i):return f'ExtResource("{i}")'
def sub(i):return f'SubResource("{i}")'
def lines(items):return '\n'.join(items)+'\n'
def node(name,t='',parent='',pos=(0,0,0),yaw=0,instance='',extra='',**props):
    attrs=f'name="{name}"'
    if t:attrs+=f' type="{t}"'
    if parent:attrs+=f' parent="{parent}"'
    if extra:attrs+=' '+extra
    if instance:attrs+=' instance='+res(instance)
    text=['\n[node '+attrs+']']
    if any(pos):text.append('position = '+v(*pos))
    if yaw:text.append('rotation = '+v(0,yaw,0))
    text.extend(f'{k} = {value}' for k,value in props.items())
    return lines(text).rstrip()
def mesh(name,model,parent,pos=(0,0,0),yaw=0,**props):
    return node(name,'MeshInstance3D',parent,pos,yaw,mesh=res(model),material_override=res('Winter'),**props)
def light(parent,pos,energy=2.4,radius=8):
    return node('Amber','OmniLight3D',parent,pos,light_color='Color(1, 0.53, 0.225, 1)',light_energy=energy,omni_range=radius,omni_attenuation=.92,distance_fade_enabled='true',distance_fade_begin=52,distance_fade_length=22)
for name,shapes in library.items():
    if name.startswith('Pallets') and not shapes:continue  # Preserve legacy step colliders.
    text=['[gd_scene format=3]',ext('ArrayMesh',f'Maps/District/{name}.res','Art'),ext('Material','Maps/District/winter.tres','Winter')]
    # Closed downhill wedges, including the flared sides visible on snow banks.
    # Retain the thin top box so the walking surface and ice group are unchanged.
    solid=name in ('PloughBank','Slide340','Steps300','Steps540')
    if solid:
        shapes=shapes[:1]
        height,depth={'PloughBank':(3.41,8),'Slide340':(3.4,8),'Steps300':(3,7),'Steps540':(5.4,12)}[name]
        snow=name in ('Slide340','PloughBank')
        width=1.65 if name=='PloughBank' else 2
        lip=width+.12 if snow else width
        points=[]
        for side in (-1,1):
            points.extend([(side*lip,-.06,depth/2),(side*lip,height-.055,-depth/2),
                           (side*(lip+.64*height if snow else width),-.06,-depth/2)])
            if snow:points.append((side*(lip+.38*height),height*.54,-depth/2))
        text.append('[sub_resource type="ConvexPolygonShape3D" id="Fill"]\npoints = PackedVector3Array('+', '.join(num(c) for pt in points for c in pt)+')')
    for i,(_,size,_,_) in enumerate(shapes):
        text.append('[sub_resource type="BoxShape3D" id="b%d"]\nsize = '%i+v(*size))
    shadow={'Fir':(5,5),'Spruce':(4,4),'Birch':(3,3),'Snowbank':(3.1,2.4),'Tower':(12,12),'Van':(4,7),'Stock':(5,3),'Snowman':(2.6,2.5),'Seat':(4,2),'Pavilion':(12,12),'Lamp':(1.7,1.7),'Flats':(48,22),'Boiler':(32,23),'School':(44,19),'Annex':(22,16)}.get(name)
    if name.startswith('Garage'):shadow=(10,11)
    if name.startswith('Cover'):shadow=(6,2.3)
    if shadow:text.insert(1,ext('PlaneMesh','Maps/District/contact.tres','Shade'))
    text.append(node(name,'StaticBody3D' if shapes else 'Node3D',extra='groups=["ice"]' if shapes and shapes[0][3] else ''))
    for i,(p,size,rot,ice) in enumerate(shapes):
        text.append(node('Collision'+str(i),'CollisionShape3D','.',p,rotation=v(*rot),shape=sub('b'+str(i))))
    if solid:text.append(node('Embankment','CollisionShape3D','.',shape=sub('Fill')))
    text.append(mesh('Visual','Art','.',visibility_range_end=215 if name in ['Boiler','Flats','School','Tower'] else 132,visibility_range_end_margin=6))
    if shadow:text.append(node('Contact','MeshInstance3D','.',(.6 if name=='Stock' else 0,.023,0),mesh=res('Shade'),scale=v(shadow[0],1,shadow[1]),cast_shadow=0,visibility_range_end=76))
    if name=='Lamp':text.append(light('.',(0,3.8,0),3,9))
    if name=='Arch':text.append(light('.',(0,2.25,0),2.1,7))
    if name=='Pavilion':text.append(light('.',(0,3.15,0),2.8,9))
    if name in ['School','Boiler','Garage0','Garage4']:text.append(light('.',(0,2.82,5.9 if name=='School' else 7.6 if name=='Boiler' else 4.12),1.85,6))
    target=dst/(name+'.tscn')
    if not target.exists() or target.read_text(encoding='utf8')!=lines(text):
        target.write_text(lines(text),encoding='utf8')
refs={}; nodes=[]; count=Counter()
def ref(key,t,path):
    refs[key]=ext(t,path,key)
    return key
def model(key):return ref(key,'PackedScene',f'Maps/District/{key}.tscn')
def scene(key):return ref(key,'PackedScene',f'Level/Scenes/{key}.tscn')
def script(k):return res(ref(k,'Script',f'Level/{k}.gd'))
def add(*a,**kw):nodes.append(node(*a,**kw))
def unique(label):
    count[label]+=1
    return label+str(count[label]).zfill(3)
def obj(m,x,z,y=0,a=0,parent=None,**props):
    add(unique(m),parent=parent or geo,pos=(cx+x,y,cz+z),yaw=a,instance=model(m),**props)
def row(x,z,n,a=0):
    for i in range(n):
        q=(i-(n-1)*.5)*6
        obj('Garage'+str((i+int(x))%6),x+q*cos(a),z-q*sin(a),0,a)
def ramp(x,z,h,a=0,ice=False,base=0):
    kind='Slide' if ice else 'Steps'
    obj(kind+str(int(h*100)),x,z,base,a)
def pad(x,z,tx,ty,tz,y=0):
    name=unique('Pad')
    dx,dz=tx-x,tz-z
    add(name,'Node3D',sector,(x,y+.04,z),extra='node_paths=PackedStringArray("landing")',script=script('pad'),kind='"pad"',landing='NodePath("Landing")',radius=1.38)
    add('Landing','Marker3D',sector+'/'+name,(dx,ty-y-.04,dz))
    add('Visual',parent=sector+'/'+name,yaw=atan2(-dx,-dz),instance=model('Boost'))
def zipline(start,end):
    name=unique('Zip')
    x,y,z=start;ex,ey,ez=end
    path=sector+'/'+name
    add(name,'Node3D',sector,start,script=script('zip'),kind='"zip"',speed=22,height=3.25,radius=2.46,grounded_only='false')
    add('Start','Marker3D',path)
    add('End','Marker3D',path,(ex-x,ey-y,ez-z))
    add('Post',parent=path,instance=model('Anchor'))
    add('FarPost',parent=path,pos=(ex-x,ey-y,ez-z),instance=model('Anchor'))
    add('Wire',parent=path,pos=(0,4.45,0),instance=model('Cable'),rotation=v(-atan2(ey-y,hypot(ex-x,ez-z)),atan2(ex-x,ez-z),0),scale=v(1,1,math.dist(start,end)))
def fence(x1,z1,x2,z2):
    dist=hypot(x1-x2,z1-z2)
    if dist<.1:return
    angle=atan2(z1-z2,x2-x1)
    n=math.ceil(dist/32)
    w=min([4,8,12,16,24,32],key=lambda k:abs(k-dist/n))
    for i in range(n):
        frac=(i+.5)/n
        obj('Fence'+str(w),x1+(x2-x1)*frac,z1+(z2-z1)*frac,a=angle,scale=v(dist/(n*w),1,1))
def gate(z,index):
    name=unique('Pass')
    add(name,'Node3D',sector,(40,0,z),pi/2,extra='node_paths=PackedStringArray("destination")',script=script('gate'),kind='"gate"',destination=f'NodePath("../../{letters[index+1]}")')
    add('Body','StaticBody3D',sector+'/'+name)
    add('Collision','CollisionShape3D',sector+'/'+name+'/Body',(0,2,0),shape=sub('Door'))
    add('Visual',parent=sector+'/'+name,instance=model('Gate'))
    obj('Marker',40,z,a=pi/2)
    for direction in [-1,1]:
        for side in [-1,1]:
            label(letters[index+int(direction<0)],40+direction*.31,2.25,z+side*3.21,direction*pi/2)
def line_models(m,pts):
    for p in pts:obj(m,*p)
def label(text,x,y,z,yaw=0):
    add(unique('Sign'),'Label3D',geo,(cx+x,y,cz+z),yaw,text=json.dumps(text,ensure_ascii=False),font_size=94,pixel_size=.012,modulate='Color(1,0.82,0.49,1)',outline_size=14,outline_modulate='Color(0.13,0.14,0.22,1)',visibility_range_end=70)
subresources=['''[sub_resource type="BoxShape3D" id="Door"]
size = Vector3(6,4,0.42)

[sub_resource type="BoxShape3D" id="SnowFloor"]
size = Vector3(480,1,320)

[sub_resource type="ShaderMaterial" id="Snow"]
shader = ExtResource("SnowShader")
shader_parameter/gouache = ExtResource("Ink")

[sub_resource type="BoxMesh" id="Floor"]
material = SubResource("Snow")
size = Vector3(480,1,320)

[sub_resource type="ShaderMaterial" id="Dusk"]
shader = ExtResource("SkyShader")

[sub_resource type="Sky" id="Sky"]
sky_material = SubResource("Dusk")

[sub_resource type="Environment" id="Evening"]
background_mode = 2
sky = SubResource("Sky")
ambient_light_source = 2
ambient_light_color = Color(0.72,0.79,1,1)
ambient_light_energy = 0.32
fog_enabled = true
fog_light_color = Color(0.53,0.59,0.78,1)
fog_density = 0.0048
fog_sky_affect = 0.04''']
ref('SkyShader','Shader','Assets/dusk.gdshader')
ref('Ink','Texture2D','Assets/paint/Gouache.png')
ref('SnowShader','Shader','Maps/District/snow.gdshader')
add('Neighbourhood','Node3D',script=script('map'),title='"Микрорайон"',**{'metadata/district':'true'})
add('Environment','Node3D','.')
add('Twilight','WorldEnvironment','Environment',environment=sub('Evening'))
add('Sun','DirectionalLight3D','Environment',rotation=v(-.72,-.55,0),light_color='Color(1,0.79,0.76,1)',light_energy=.43,shadow_enabled='true',directional_shadow_max_distance=105,shadow_bias=.045)
add('Geometry','Node3D','.')
add('Ground','StaticBody3D','Geometry',(0,-.5,0))
add('Floor','MeshInstance3D','Geometry/Ground',mesh=sub('Floor'))
add('Collision','CollisionShape3D','Geometry/Ground',shape=sub('SnowFloor'))
add('Sectors','Node3D','.')
add('Horn',parent='.',instance=scene('HopeHorn'),visible='false')
letters='ABCD'
# Centres, north and south street limits, and the world Z of each gate.
layouts=[(-120,34,-21,89,[-12,9,30]),(-40,-20,-80,40,[-34,-4,26]),(40,22,-45,89,[-35,-4,27]),(120,-26,-90,38,[])]
# District-local bounds. Keep spawn streets and connections neutral.
locations=[
    [('Гаражи',0,12,56,68),('Детский двор',0,-38,60,26)],
    [('Школа',0,31,56,42),('Котельная',0,-32,58,40)],
    [('Беседки',0,-21,54,66),('Верёвочный парк',0,38,58,48)],
    [('Северный бастион',0,-13,50,24),('Южный бастион',0,13,50,24)]
]
def start(index):
    global cx,cz,geo,sector
    cx,cz,lo,hi,passes=layouts[index]
    letter=letters[index]
    geo='Geometry/'+letter
    sector='Sectors/'+letter
    add(letter,'Node3D','Geometry')
    title=['Жилой двор','Школа и котельная','Зимний парк','Последний рубеж'][index]
    add(letter,parent='Sectors',pos=(cx,0,cz),instance=scene('Sector'),title='"'+letter+' · '+title+'"',order=index,final_sector='true' if index==3 else 'false')
    add('Bounds',parent=sector,pos=(0,0,(lo+hi)*.5-cz),instance=scene('SectorBoundary'),box_override=v(80.05,38,hi-lo+.05))
    for number,(name,x,z,width,depth) in enumerate(locations[index],1):
        key=letter+str(number)
        add(key,parent=sector,pos=(x,0,z),instance=scene('FinalCaptureZone' if index==3 else 'CaptureZone'),
            title=f'"{key} · {name}"',box_override=v(width,30,depth))
    for side in [-1,1]:
        for j,z in enumerate([-13,-6,0,6,13]):
            add(('Attack' if side<0 else 'Defence')+str(j+1),parent=sector,pos=(side*34,.11,z),yaw=side*pi/2,instance=scene('TeamSpawn'),team=int(side>0))
        for z in [-5,5]:obj('Cover3',side*30,z,0,pi/2)
        obj('Van',side*30,0,a=pi*.5)
    for z in [lo-cz,hi-cz]:fence(-40,z,40,z)
    if index==0:fence(-40,lo-cz,-40,hi-cz)
    if index==3:fence(40,lo-cz,40,hi-cz)
    if index<3:
        first=min(lo,layouts[index+1][2])
        for z in passes:
            fence(40,first-cz,40,z-3-cz)
            gate(z-cz,index)
            first=z+3
        fence(40,first-cz,40,max(hi,layouts[index+1][3])-cz)

# A. Staggered rows; the two long roof routes leave a low cross street clear.
start(0)
row(-6,-15,4);row(7,15,4,pi)
row(-20,6,3,pi/2);row(20,-6,3,-pi/2)
row(22,22,3,pi);row(-22,-25,3)
row(-7,33,5,pi);row(19,-34,3)
row(23,-44,3);row(-24,42,3,pi)
ramp(-6,-7.55,3.4,0,True);ramp(7,7.55,3.4,pi,True)
obj('PloughBank',-20,-7,a=pi);obj('PloughBank',21.3,7)
obj('PloughBank',-14,25.55,a=pi);ramp(13,-26.55,3.4,0,True)
zipline((-14,3.45,-15),(16,3.45,15))
zipline((-17,3.45,33),(21,3.45,22))
pad(-12,10,-13,3.41,-15);pad(13,-9,15,3.41,15)
pad(-6,32,-1,3.41,15,3.41);pad(22,-23,17,3.41,-34)
for s in [-1,1]:
    obj('Stock',s*4,-s*3)
    obj('Cover1',s*11,s*2.5,a=pi*.5)
    obj('Cover2',s*12,-s*4,a=pi*.5)
    obj('Cover1',0 if s<0 else 1,s*15,3.46)
    obj('Stock',s*20,-s*10,3.46)
    obj('Van',s*25,s*16)
    obj('Cover3',s*5,s*24)
    obj('Stock',s*27,-s*19)
    obj('Lamp',s*9,-s*8)
    obj('Lamp',s*29,s*20)
    obj('Lamp',-s*18,s*24)
line_models('Stock',[(26,-31),(-12,41),(28,31),(-31,29),(2,-45)])
line_models('Van',[(-27,-39),(-4,-24),(13,42),(32,-38)])
line_models('Spruce',[(-34,-21),(32,16),(33,33),(20,38),(-34,33),(26,-26)])
line_models('Birch',[(32,-30),(-33,-32),(2,40),(-29,21),(-30,-45),(11,-51)])
obj('Play0',-6,-37);obj('Play1',-18,-37);obj('Play2',6,-37)
obj('Rope',-12,-37);obj('Tube',0,-37)
ramp(-6,-42.5,3,pi,True);ramp(6,-31.5,3,0,True)
obj('Swing',-20,-45);obj('Lookout',-24,-32)
obj('Seat',-11,-48);obj('Cover2',-2,-30);obj('Tyres',8,-42)
zipline((-24,2.965,-32),(19,3.41,-34))
pad(-13,-30,-12,2.995,-37);pad(9,-44,17,3.41,-44)
obj('Lamp',-11,-40);obj('Lamp',18,-39);obj('Lamp',23,39);obj('Lamp',-22,33)
line_models('Cover2',[(-12,-47),(15,-27),(0,43),(30,45),(-30,-34)])
label('ГСК  •  98',0,2.52,-11.38)
line_models('Tyres',[(-10,4),(10,-4),(-15,-10),(24,10),(-27,-22),(9,20),(-15,37)])
line_models('Drums',[(7,-10),(-14,12),(-8,29),(26,-17),(20,28),(-20,-33)])
line_models('Stock',[(11,16,3.46),(-11,-15,3.46),(25,23,3.46),(-18,10,3.46)])
# B. Two facing courtyards across a neutral service street, with separate
# roof loops. Keep pipe flanges seated on the north plant and south annex.
start(1)
obj('School',-6,37,a=pi)
obj('FireEscape',2.9,30.82,a=pi/2)
label('ШКОЛА  № 98',-6,4.08,31.58,pi)
obj('Annex',-22,15.5,a=pi)
obj('Court',-7,20)
obj('Hoop',-7,10.6);obj('Hoop',-7,30,a=pi)
row(20,40,3,pi)
ramp(20,32.55,3.4,pi,True)
obj('Van',-26,33,a=pi*.5)
obj('Stock',-20,25);obj('Cover1',-14,22,a=pi/2)
obj('Cover2',1,20,a=pi/2);obj('Cover1',8,26)
obj('Seat',-15,29);obj('Seat',-13,11,a=pi)
obj('Cover3',-17,46);obj('Stock',4,46)
obj('Stock',-14,34,7.16);obj('Cover2',4,34,7.16)
obj('Cover2',24,23);obj('Stock',11,17)
zipline((-21,3.81,15),(-4,7.16,37))
pad(-24,23,-22,3.81,15);pad(6,23,1,7.16,35)
pad(-11,48,-10,7.16,39);pad(23,47,24,3.41,40)

obj('Boiler',20,-33)
obj('HeatExchange',-5.33,-30.5)
obj('CourtMains',0,-9);obj('SchoolMains',0,-9)
obj('ServiceDeck',9.08,-8,a=-pi/2)
obj('ServiceDeck',-13,-2.92,a=pi)
label('КОТЕЛЬНАЯ',20,4.08,-26.1)
row(-20,-40,3)
obj('Van',-20,-20,a=pi*.5)
obj('Stock',-24,-30);obj('Cover3',-14,-27,a=pi/2)
obj('Cover2',4,-33,a=pi/2);obj('Stock',6,-43)
obj('Cover1',-7,-19);obj('Stock',2,-15)
obj('Cover2',22,-19);obj('Drums',18,-24)
obj('Stock',-7,-33,7.16);obj('Cover1',17,-29,7.16)
zipline((-22,3.41,-40),(-3,7.16,-31))
zipline((-6,7.16,-28),(16,7.16,-33))
pad(-18,-33,-18,3.41,-40);pad(-2,-21,-4,7.16,-28)
pad(23,-22,21,7.16,-30);pad(11,-44,16,7.16,-34)

# Low cover interrupts sight lines from the two spawn streets.
obj('Van',-22,-6,a=pi/2);obj('Cover3',-17,7)
obj('Stock',-7,-4);obj('Cover2',0,7);obj('Cover2',2,-6,a=pi/2)
obj('Van',23,9,a=pi/2);obj('Cover1',23,-7);obj('Stock',10,7)
line_models('Drums',[(-19,-11),(-14,-45),(10,-29),(27,-16),(8,-2)])
line_models('Tyres',[(-28,-26),(25,15),(12,34),(-16,1)])
for x,z in [(-29,25),(-14,48),(10,46),(26,29),(27,-43),(-15,-17),(6,-22),(-26,-46),(-4,7),(19,-9)]:
    obj('Lamp',x,z)
for x,z in [(-29,44),(-25,47),(7,13),(10,37),(31,31),(-12,10),(-27,-13)]:
    obj('Birch',x,z)
for x,z in [(-30,-45),(28,-48),(30,46),(32,-20),(-32,19),(31,20),(-19,45),(-30,-33)]:
    obj('Fir',x,z)
# C. Gazebo, frozen stream, a sheltered grove and the southern playground.
start(2)
obj('Pavilion',0,0)
for k,x in enumerate(range(-30,31,6)):
    obj('Floe',x,13+2.7*sin(x*.13),a=pi/2+cos(.13*x)*.3)
for i in [-1,1]:
    obj('Cover2',i*6,i*5,a=.28)
    obj('Seat',i*3,-i*6,a=pi if i<0 else 0)
    obj('Snowman',i*7,-i*4.4,a=pi*.5)
    for j in [-1,1]:
        obj('Lamp',i*9,j*7)
        obj('Seat',i*14,j*9,a=pi/2*i)
        obj('Stock',i*(18.5 if j<0 else 24),j*12)
        obj('Cover2',i*16,j*3,a=pi/2)
    obj('Cover2',i*8,-18)
    obj('Cover2',i*11,21)
    obj('Stock',i*23,-31)
    obj('Lamp',i*17,-24)
    obj('Lamp',i*21,19)
    obj('Snowman',i*19,29)
    obj('Lookout',i*24,-22)
    ramp(i*24,-16.6,3)
    obj('Lookout',i*26,23)
    ramp(i*26,28.5,3,0,True)
    zipline((i*24,3,-22),(i*26,3,23))
    pad(i*19,17,i*26,2.965,23)
    pad(i*16,-15,i*24,2.965,-22)
    obj('Swing',i*21,54)
    obj('Lamp',i*16,41)
    obj('Cover1',i*5,31)
    obj('Stock',i*21,30)
    obj('Snowman',i*18,49)
    obj('Seat',i*16,45)
    obj('Cover1',i*18,31)
    obj('Cover2',i*24,39,a=pi/2)
    obj('Seat',i*30,34,a=-i*pi/2)
    obj('Cover2',i*28,-46)
    obj('Lamp',i*25,-48)
for x,z in [(-22,5),(-13,-8),(12,5),(21,-6),(-6,-12),(6,-13),(17,-19),(-17,11),(-11,15),(10,16),(27,7),(-28,-11)]:
    obj('Fir',x,z)
for x,z in [(-19,-8),(14,-9),(21,8),(-28,9),(-7,17),(5,18),(14,-23),(-11,-23),(2,-29),(-31,22),(33,24)]:
    obj('Birch',x,z)
for x,z in [(-6,-34),(7,-36),(-31,-39),(30,38),(-18,50),(18,50),(20,-34)]:
    obj('Lamp',x,z)
for x,z in [(-15,-35),(0,-41),(11,-31),(-32,-34),(27,48),(-27,49)]:obj('Seat',x,z)
obj('Pavilion',-3,-48);obj('Pavilion',8,-30)
for x in [-30,-19,16,30]:
    obj('Snowman',x,-40)
obj('Play0',0,35);obj('Play1',-12,35);obj('Play2',12,35,a=pi/2)
obj('Tube',-6,35);obj('Rope',6,35)
ramp(0,40.5,3,0,True);ramp(-12,29.5,3,pi,True);ramp(17.5,35,3,pi/2)
ramp(0,29.5,3,pi)
obj('Swing',-20,28);obj('Swing',15,-29)
pad(4,42,4.5,2.995,35);pad(12,27,7.5,2.995,35)
line_models('Cover2',[(-6,44),(5,52),(-6,27),(-25,-26),(15,-42),(32,-29)])
# Two linked circuits, with a second tier above the south snow slides.
for side in [-1,1]:
    obj('Rope',12*side,41,a=pi/2)
    obj('Play0',12*side,47)
    obj('Rope',6*side,47)
    obj('Lookout',24*side,47,a=pi/2)
    obj('Rope',18*side,47)
    ramp(12*side,52.5,3,0,True)
    pad(21*side,41,24*side,2.965,47)
    pad(6*side,56,6*side,2.995,47)
    obj('Lookout',17*side,23)
    zipline((17*side,2.965,23),(24*side,2.965,47))
    obj('Lookout',19*side,-39)
    pad(18*side,-31,19*side,2.965,-39)
obj('Play0',0,47)
zipline((-19,2.965,-39),(19,2.965,-39))
# D. Four stone arches through snow masonry, bastions and independent upper routes.
start(3)
for s in [-1,1]:
    for t in [-1,1]:
        obj('Tower',20*s,20*t)
        obj('WallLanding' if s==t else 'Wall10',s*10.55,20*t,a=pi if t>0 else 0,scale=v(1.13,1,1))
        obj('Wall10',s*20,10.55*t,a=pi/2,scale=v(1.13,1,1))
        if s!=t:obj('Stock',s*13,t*12)
        obj('Lamp',s*15,t*8)
        obj('Cover2',s*6,t*5,a=t*s*pi*.25)
        obj('Cover3',s*29,t*22,a=pi/2)
        obj('Fir',s*26,t*25)
        obj('Lamp',s*31,t*18)
    obj('Arch',s*20,0,a=pi/2);obj('Arch',0,s*20)
    ramp(s*10.55,s*12.06,5.4,0 if s<0 else pi)
    obj('Cover2',s*11,0,a=pi/2)
    obj('Cover1',0,s*11)
    obj('Snowman',s*25,-s*7)
    obj('Stock',s*11,s*27)
    obj('Lamp',s*6,s*26)
    pad(s*13,s*15,s*20,7.22,s*20)
    pad(s*28,-s*15,s*20,7.22,-s*20)
    obj('Pipe24',s*18,-35)
    for x in [6,30]:obj('ReturnBend',s*x,-35,a=0 if s*(x-18)>0 else pi)
    obj('Van',s*13,34)
    obj('Cover2',s*5,-28)
    obj('Stock',s*17,-42)
    obj('Seat',s*26,35)
    obj('Fir',s*28,-30)
    obj('Fir',s*9,33)
    obj('Lamp',s*21,-38)
    obj('Lamp',s*22,39)
zipline((-20,7.24,20),(20,7.24,20))
zipline((-20,7.24,-20),(20,7.24,-20))
pad(10,-27,10,5.4,-20)
row(-14,46,5,pi);row(21,48,4,pi)
row(7,-48,5);row(-20,-51,3)
obj('Van',-20,-41);obj('Stock',16,41)
obj('Cover2',-2,37);obj('Lamp',-7,41)
obj('Spruce',5,46);obj('Birch',2,-39)
obj('Snowman',-4,-28)
line_models('Drums',[(23,-40),(-22,39),(31,28),(-27,-32)])
line_models('Stock',[(4,14),(-5,-14),(13,-29),(-13,31)])
for sx in [-1,1]:
    for sz in [-1,1]:
        obj('Cover1',sx*3.5,sz*3,a=-sx*sz*.72)

# Apartment courts enclose the play space. Leave alleys open between the wings.
geo='Geometry/Streets'
add('Streets','Node3D','Geometry')
cx=cz=0
for index,(x,z,lo,hi,passes) in enumerate(layouts):
    for sign,edge in [(-1,lo),(1,hi)]:
        for i in [-1,1]:
            obj('Flats',x+i*17,edge+sign*16,a=pi if sign>0 else 0)
            for k in range(3):
                obj('Van',x+i*17+k*5-6,edge+sign*5,a=pi/2)
        for k in range(9):
            xx=x+(k-4)*8
            obj('Lamp' if k%3==0 else 'Birch',xx,edge+sign*2)
            obj('Fir' if k%2 else 'Spruce',xx+random.uniform(-1.7,1.7),edge-sign*3.4)
            if k%3==1:obj('Seat',xx,edge-sign*6,a=pi if sign>0 else 0)
    for side in [-1,1]:
        for zz in range(lo+6,hi-4,9):
            if abs(zz-z)<20:continue
            if any(abs(zz-entry)<5 for entry in (passes if side>0 else layouts[index-1][4] if index else [])):continue
            obj(random.choice(['Spruce','Fir','Birch']),x+side*36,zz)
    for xx in range(-23,26,8):
        if index==2 and abs(xx)<10:continue
        for sign,edge in [(-1,lo),(1,hi)]:
            if index==1 and sign==1 and xx>10:continue
            spot=(x+xx,edge-sign*9)
            # Pull the street tree line clear of the end garages in A.
            if index==0:
                spot={(-143,80):(-147,83),(-135,80):(-132,83),(-127,-12):(-123,-17),(-103,-12):(-101,-17),(-95,-12):(-92,-17)}.get(spot,spot)
            obj(random.choice(['Fir','Spruce','Birch']),*spot)
for i in [-1,1]:
    for j in range(-2,3):
        obj('Flats',i*177,j*34,a=-i*pi/2)
        obj('Lamp',i*165,j*34+4)
        obj('Van',i*166,j*34-2)
for x,z in [(-105,-58),(-141,-63),(-62,78),(-25,79),(19,-84),(61,-84),(100,70),(136,71)]:
    obj('Flats',x,z)
for sign in [-1,1]:
    for i in range(-5,6):
        obj('Flats',i*36,sign*133,a=pi if sign>0 else 0,scale=v(1,1+(i%3)*.35,1))
    for i in range(-3,4):
        obj('Flats',sign*207,i*35,a=-sign*pi/2,scale=v(1,1+(i%3)*.35,1))
for d in ['CaptureZones','SpawnPoints','Boundaries','Gates','MovementObjects','Interactables','Decorations']:add(d,'Node3D','.')
output=root/'Maps/Neighbourhood.tscn' if '--replace-layout' in sys.argv else root/'Tools/out/Neighbourhood.tscn'
output.write_text(lines(['[gd_scene format=3]',*refs.values(),*subresources,*nodes]),encoding='utf8')
print(output,len(nodes),'nodes',sum(count.values()),'modules')
