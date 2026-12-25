"""Blender batch model library for the district. Coordinates in game metres, Y up."""
import bpy, math, random, struct, json
from pathlib import Path
from math import sin, cos, pi, sqrt, atan2, hypot
from mathutils import Vector, Matrix
root=Path(__file__).resolve().parents[1]
import sys
sys.path.insert(0,str(root/'Tools'))
from finish_mesh import unwrap
out=root/'Tools/out/district'
bpy.context.preferences.filepaths.save_version=0
out.mkdir(parents=True,exist_ok=True)
bpy.ops.wm.read_factory_settings(use_empty=True)
random.seed(98)
R=random.uniform
S='edf4ff'; I='8fcdf4'; F='b9c9e6'; M='38405a'; K='212638'; W='915643'; T='c38150'; O='ffab3a'; Y='ffdf8a!'; L='fcaa49!'; B='3471bb'; A='c13939'; G='427a70'
library={}
def color(hexcode,shade=1):
    return (*[min(255,round(int(hexcode[i:i+2],16)*shade)) for i in [0,2,4]],0 if hexcode.endswith('!') else 255)
def shape(verts,faces,c,center):
    base=len(vs)
    pts=[Vector(p) for p in verts]
    vs.extend((x,-z,y) for x,y,z in pts)
    for indices in faces:
        a,b,d=[pts[i] for i in indices[:3]]
        if (b-a).cross(d-a).dot(a-Vector(center))<0:indices=indices[::-1]
        fs.append(tuple(base+i for i in indices))
        codes.append(c)
        cols.append(color(c,R(.96,1.025) if not c.endswith('!') else 1))
def hull(p,w,h,d,mat,yaw=0,lip=0,tilt=0):
    v=[]; f=[]
    w/=2;d/=2;h/=2
    rot=Matrix.Rotation(yaw,3,'Y')@Matrix.Rotation(tilt,3,'X')
    cut=min(w*.38,d*.38,lip)
    for y,inset in ([(-h,0),(h-min(lip*.58,h),0),(h,cut*.6)] if lip else [(-h,0),(h,0)]):
        a,b=w-inset,d-inset
        poly=[(-a,-b),(a,-b),(a,b),(-a,b)] if not lip else [(-a+cut,-b),(a-cut,-b),(a,-b+cut),(a,b-cut),(a-cut,b),(-a+cut,b),(-a,b-cut),(-a,-b+cut)]
        n=len(poly)
        v.extend(Vector(p)+rot@Vector((x,y,z)) for x,z in poly)
        if len(v)>n:
            j=len(v)-n*2
            for i in range(n):
                k=(i+1)%n
                f.append([j+i,j+k,j+k+n,j+i+n])
    f.extend([list(range(n)),list(range(len(v)-n,len(v)))])
    shape(v,f,mat,p)
def box(x,y,z,w,h,d,c,solid=False,yaw=0,lip=0,tilt=0):
    if not lip and min(w,h,d)>.245 and max(w,d,h)<9:lip=min(.055,.105*min(w,h,d))
    hull((x,y,z),w,h,d,c,yaw,lip,tilt)
    if solid:coll(x,y,z,w,h,d,yaw,tilt,solid=='ice')
def coll(x,y,z,w,h,d,yaw=0,tilt=0,ice=False):
    bodies.append([[x,y,z],[w,h,d],[tilt,yaw,0],ice])
def rod(a,b,r,c,n=8,r2=None):
    a=Vector(a);b=Vector(b);d=(a-b).normalized()
    u=d.orthogonal().normalized();v=d.cross(u)
    rings=[u*cos(2*pi*i/n)+v*sin(2*pi*i/n) for i in range(n)]
    pts=[a+t*r for t in rings]+[b+t*(r if r2 is None else r2) for t in rings]
    faces=[list(range(n)),list(range(n,n*2))]
    for i in range(n):
        k=(i+1)%n
        faces.append([i,k,n+k,n+i])
    if r>.26 and n>=10 and (a-b).length>.65 and r2 is None:
        # A turned edge catches the light on cylindrical drums, caps and main pipes.
        cut=min(.064,r*.115)
        pts=[point+axis*size for point,size in [(a,r-cut),(a-d*cut,r),(b+d*cut,r),(b,r-cut)] for axis in rings]
        faces=[list(range(n)),list(range(3*n,4*n))]
        for j in range(3):
            for i in range(n):
                k=(i+1)%n
                faces.append([j*n+i,j*n+k,(j+1)*n+k,(j+1)*n+i])
    shape(pts,faces,c,(a+b)*.5)
def cyl(x,y,z,r,h,c,n=12,r2=None):rod((x,y,z),(x,y+h,z),r,c,n,r2)
def mound(x,y,z,w,h,d,c=S,n=10):
    pts=[];faces=[]
    for height,scale in [(0,1),(.48,.89),(.86,.59),(1,.2)]:
        for i in range(n):
            a=2*pi*i/n
            s=scale*R(.87,1.1)
            pts.append((x+w*s*cos(a),y+height*h,z+d*s*sin(a)))
            j=len(pts)-1
            if j>=n:
                k=j+1 if i<n-1 else j+1-n
                faces.append([j-n,k-n,k,j])
    faces.append(list(range(n*3,n*4)))
    shape(pts,faces,c,(x,y+.32*h,z))
def make(name):
    global vs,fs,cols,bodies,codes
    codes=[]
    vs=[];fs=[];cols=[];bodies=[]
    return name
def save(name):
    # A generated slide may supersede its first study. Store one mesh and pivot.
    if name in library:
        old=bpy.data.objects.get(name)
        if old:
            data=old.data
            bpy.data.objects.remove(old,do_unlink=True)
            bpy.data.meshes.remove(data)
    mesh=bpy.data.meshes.new(name)
    mesh.from_pydata(vs,[],fs)
    mesh.update()
    unwrap(mesh,name,codes)
    attr=mesh.color_attributes.new(name="Paint",type='BYTE_COLOR',domain='CORNER')
    for poly,co in zip(mesh.polygons,cols):
        for li in poly.loop_indices:attr.data[li].color_srgb=tuple(ch/255 for ch in co)
    obj=bpy.data.objects.new(name,mesh)
    bpy.context.collection.objects.link(obj)
    obj.location=(len(library)%10*48,len(library)//10*48,0)
    mesh.calc_loop_triangles()
    data=bytearray()
    for tri in mesh.loop_triangles:
        nx,ny,nz=tri.normal
        for li in reversed(tri.loops):
            idx=mesh.loops[li].vertex_index
            u,v=mesh.uv_layers[0].data[li].uv
            slot,occ=mesh.uv_layers[1].data[li].uv
            x,y,z=mesh.vertices[idx].co
            data.extend(struct.pack('<10f4B',x,z,-y,nx,nz,-ny,u,1-v,slot,1-occ,*cols[tri.polygon_index]))
    (out/(name+'.surface')).write_bytes(data)
    library[name]=bodies
def drift(x,z,w,d,y,h=.22):box(x,y+h/2,z,w,h,d,S,lip=.16)
def flag(x,y,z,c):
    cyl(x,y,z,.065,3.8,M)
    cyl(x,y+3.8,z,.105,.15,O)
    for i in range(6):
        box(x+.14+i*.265,y+3.25+.08*sin(i*1.3),z+.12*sin(i),.29,1,.05,c,yaw=-.42*cos(i))
def crate(x,y,z,w=1.3):
    box(x,y+w*.5,z,w,w,w,'906140',True,lip=.04)
    for a in [-1,1]:
        for b in [-1,1]:
            box(x+a*w*.43,y+w/2,z+b*w*.49,.14,w,.09,T)
            box(x,y+w*(.5+b*.41),z+a*w*.49,w,.14,.08,T)
            box(x+a*w*.49,y+w/2,z+b*w*.43,.08,w,.14,T)
    drift(x,z,w+.07,w+.08,y+w,.11)
def brick(x,y,z,w,h,d,yaw=0):
    box(x,y,z,w,h,d,random.choice([S,'e2eafb','dbe5fd','d3e2f6']),yaw=yaw,lip=.11)
name=make('Stock')
crate(0,0,0);crate(1.43,0,0);crate(1.43,1.3,0,1.1)
save(name)
name=make('Snowbank')
for i in range(7):mound(R(-.6,.6),-.06,R(-.43,.43),R(.52,.9),R(.45,.86),.72)
save(name)
for high in [1,2,3]:
    name=make('Cover'+str(high))
    for j in range(high):
        for i in range(4):brick(i-1.5,j*.63+.32,0,.995,.635,.86)
    coll(0,high*.315,0,4,.63*high,.86)
    save(name)
name=make('Lamp')
cyl(0,0,0,.31,.16,M,8,.27)
cyl(0,.36,0,.24,.17,M,8,.15)
cyl(0,3.72,0,.15,.2,K,8,.24)
cyl(0,4.668,0,.51,.07,K,4)
cyl(0,5.02,0,.098,.16,M,8,.026)
cyl(0,0,0,.21,.45,K);cyl(0,.35,0,.103,3.65,M,8,.066)
cyl(0,3.9,0,.27,.12,K,4,.4);cyl(0,4,0,.32,.72,Y,4,.47)
cyl(0,4.72,0,.61,.32,M,4,.1);cyl(0,4.81,0,.52,.27,S,4,.08)
for i in range(4):
    a=i*pi/2
    rod((.32*cos(a),4,.32*sin(a)),(.47*cos(a),4.74,.47*sin(a)),.037,K,5)
save(name)
name=make('Seat')
for x in [-1.06,1.06]:
    box(x,.34,0,.11,.68,.62,M);box(x,.85,-.26,.1,.76,.1,K)
for i in range(3):box(0,.6,-.19+.21*i,2.9,.12,.19,T)
for i in range(2):box(0,.86+.22*i,-.25,2.9,.19,.1,W)
drift(0,-.25,2.93,.16,1.17,.09)
coll(0,.58,0,2.9,1.16,.65)
save(name)
name=make('Snowman')
for y,r in [(0,.75),(.88,.58),(1.6,.45)]:mound(0,y,0,r,r*1.65,r)
cyl(0,1.62,0,.47,.16,A)
box(.21,1.41,.5,.21,.71,.12,A)
cyl(0,2.27,0,.53,.07,M);cyl(0,2.34,0,.33,.41,K)
for s in [-1,1]:
    cyl(s*.155,2.04,.42,.054,.09,K)
    rod((s*.44,1.28,0),(s*1.2,1.7,0),.044,W)
rod((0,1.96,.4),(0,1.92,.88),.104,'ff7420',7,.01)
for y in [1.01,1.25,1.45]:cyl(0,y,.55,.06,.12,K)
coll(0,1,0,1.02,2,1.02)
save(name)
for form in [0,1,2]:
    name=make(['Fir','Spruce','Birch'][form])
    height=[8,5.6,7.8][form]
    cyl(0,0,0,.34,height,'524353' if form!=2 else 'bcb4ae',9,.085)
    coll(0,height*.4,0,.58,height*.8,.58)
    if form!=2:
        # Drooping branches in overlapping whorls with broken snow lips.
        for i in range(4):
            y=(.165+i*.174)*height
            radius=height*(.278-i*.045)
            n=16
            tips=[(2*pi*j/n+i*.405, R(.9,1.08) if j%2 else R(.62,.78),
                   R(-.046,-.016) if j%2 else R(.006,.026)) for j in range(n)]
            for snow in (False,True):
                rings=[(.04,.45),(.05,.94),(.088,.88),(.196,.42),(.329,.035)] if snow else [(.08,.14),(0,1),(.09,.79),(.258,.055)]
                pts=[];faces=[]
                for k,(rise,span) in enumerate(rings):
                    for j,(a,w,dip) in enumerate(tips):
                        r=radius*span*w
                        pts.append((cos(a)*r+.085*rise,y+height*(rise+dip*span),sin(a)*r))
                        if k:
                            l=k*n+j; m=k*n+(j+1)%n
                            faces.append([l-n,m-n,m,l])
                end=len(pts)-n
                faces.extend([list(range(n)),list(range(end,end+n))])
                shape(pts,faces,S if snow else ['214454','2b505a'][i%2],(0,y+.112*height,0))
    else:
        for i in range(15):
            a=i*2.39
            y=2+i*.33
            cyl(0,y,0,.35-y*.03,.086,K,7)
            p=Vector((cos(a)*1.95,y+1.24,sin(a)*1.95))
            rod((0,y,0),p,.14,M,6,.06)
            for k in [-1,0,1]:
                end=p+Vector((cos(a+k),R(.7,1.92),sin(a+k)))
                rod(p,end,.063,M,5,.018)
                rod(p+Vector((0,.05,0)),end,.035,S,5,.012)
    mound(0,-.05,0,1.08,.34,1)
    save(name)

# Apartments, school frontage, district heating and metal lock-ups.
for kind in ['Flats','School','Boiler','Annex']:
    name=make(kind)
    flats=kind=='Flats'
    floors,w,d,c={'Flats':(5,32,12,'9a7e7b'),'School':(2,30,10,'b68a6e'),'Boiler':(2,20,13,'994f40'),'Annex':(1,13,9,'936755')}[kind]
    h=floors*3.35+.46
    box(0,h/2,0,w,h,d,c,not flats)
    box(0,.35,0,w+.18,.7,d+.18,'5b5360')
    for s in [-1,1]:
        for j in range(floors):
            y=j*3.35+2.25
            box(0,y+1.23,s*d/2,w,.09,.19,'786375')
            count=round(w/3.3)
            for i in range(count):
                x=(i-(count-1)*.5)*w/count
                z=s*(d/2+.03)
                lit=random.random()<(.4 if flats else .69)
                glass=random.choice([Y,L,'ffd8a2!']) if lit else '414b66'
                box(x,y,z,2.25,1.93,.11,'544d60')
                box(x,y,z+s*.082,2.02,1.69,.035,glass)
                for k in [-.42,.42]:box(x+k,y,z+s*.12,.063,1.75,.05,M)
                box(x,y+.31,z+s*.12,2.03,.076,.05,M)
                box(x,y-.93,z+s*.13,2.31,.1,.31,S)
                if flats and j and i%3==1:
                    box(x,y-.85,z+s*.57,2.96,.21,1.21,'565167')
                    box(x,y-.35,z+s*1.14,2.95,.86,.12,random.choice(['796061','586478','6f7776']))
                    box(x,y+.12,z+s*1.15,3,.12,.17,S)
        for x in ([-10,9] if flats else [0]):
            z=s*d/2
            box(x,1.54,z+s*.22,3.54,3.08,.54,M)
            for i in [-1,1]:
                box(x+.76*i,1.48,z+s*.51,1.43,2.8,.12,W)
                box(x+.76*i,1.96,z+s*.59,1.1,1.37,.05,Y)
                box(x+.76*i,1.12,z+s*.59,.93,.12,.08,O)
            box(x,3.16,z+s*.73,4.6,.27,2.21,'63454b')
            drift(x,z+s*.73,4.72,2.29,3.29)
            box(x,.11,z+s*.55,4,.22,1.73,'b3abc2')
    box(0,h-.2,0,w+.49,.28,d+.5,M)
    drift(0,0,w+.54,d+.6,h-.06,.24)
    # Continuous plinth, pilasters, rainwater shoes and setback cornice.
    for sign in (-1,1):
        for level in range(floors):
            ribbon=level*3.35+.81
            box(0,ribbon,sign*(d/2+.088),w,.14,.245,'a39691')
        for side in (-1,1):
            x=side*(w*.5-.24)
            z=sign*(d*.5+.115)
            box(x,h*.5,z,.43,h-.21,.22,'796472')
            for level in range(floors):
                box(x,level*3.35+.8,z,.58,.24,.31,'b9aba5')
            x-=side*.52
            cyl(x,.31,z+.1*sign,.093,h-.38,M)
            for level in range(floors):cyl(x,level*3.35+1.4,z+.1*sign,.13,.093,K)
            rod((x,.49,z+.1*sign),(x,.16,z+.4*sign),.127,M)
        for door in ([-10,9] if flats else [0]):
            for side in [-1,1]:
                x=door+side*1.6
                rod((x,2.4,sign*(d/2+.3)),(x,3.04,sign*(d/2+1.57)),.066,M)
                box(x,2.11,sign*(d/2+.335),.17,.54,.16,Y)
            box(door,3.01,sign*(d/2+1.83),4.59,.135,.123,M)
        box(0,h-.51,sign*(d/2+.15),w+.18,.115,.22,'c9aba2')
        if not flats:
            # Previously blank gable ends.
            for level in range(floors):
                for i in [-1,0,1]:
                    x=sign*(w*.5+.055)
                    y=level*3.35+2.18
                    z=i*2.83
                    box(x,y,z,.11,1.94,1.74,M)
                    box(x+sign*.074,y,z,.054,1.72,1.5,L if (i+level)%2 else '414b66')
                    box(x+sign*.132,y,z,.06,1.82,.076,K)
                    box(x+sign*.132,y+.31,z,.06,.073,1.53,K)
                    box(x+sign*.08,y-.95,z,.34,.12,1.96,S)
    for x in [-1,1]:
        for i in range(3):
            box(x*(w*.32-i*1.32),h+.65,-d*.34,1,1.14,1.18,'776879')
            drift(x*(w*.32-i*1.32),-d*.34,1.09,1.26,h+1.21,.12)
        if not flats:coll(x*(w*.32-1.3),h+.67,-d*.34,3.6,1.33,1.24)
    if kind=='Boiler':
        for k in range(7):
            cyl(4,h+k*2.7,-1,2.18-k*.154,2.72,'b25842' if k%2==0 else 'dfcec1',20,2.04-k*.154)
            cyl(4,h+k*2.7,-1,2.24-k*.154,.19,M,20)
        cyl(4,h+18.9,-1,1.23,.25,K,20)
        coll(4,h+9.5,-1,3.45,19,3.45)
    if flats:
        for side in (-1,1):
            for floor in range(5):
                for z in (-3,2):
                    box(side*16.02,2.4+floor*3.35,z,.12,1.76,1.59,M)
                    for j in [-1,1]:
                        box(side*16.1,2.4+floor*3.35,z+j*.36,.08,1.51,.64,L if floor in [1,3] else '485774')
                box(side*16.1,1+floor*3.35,0,.24,.14,12.25,'816866')
            box(side*15.25,8.48,6.25,.17,16.98,.2,M)
        for x in [-12,8]:
            box(x,17.92,-3,3.8,1.34,2.34,'7f6765')
            drift(x,-3,4,2.46,18.55)
            cyl(x,18.5,-3,.054,3.2,K)
            for y in [20,21,21.5]:box(x,y,-3,1.5,.07,.07,K)
    save(name)
for i,c in enumerate(['864337','587276','786150','496985','516c52','704149']):
    name=make('Garage'+str(i))
    box(0,1.58,0,5.93,3.16,6.65,'756c6b',True)
    box(0,1.58,3.37,5.59,3.14,.13,K)
    for sign in [-1,1]:
        box(sign*1.31,1.48,3.46,2.58,2.87,.09,c)
        for k in range(8):box(sign*(.2+.314*k),1.51,3.52,.045,2.7,.04,c)
        for y in [.42,2.5]:
            box(sign*2.4,y,3.56,.52,.138,.08,M)
        box(sign*.19,1.48,3.6,.095,.34,.1,K)
    box(0,3.16,0,6.03,.15,6.97,M)
    for sign in (-1,1):
        box(sign*2.79,1.54,3.44,.165,3.05,.22,'443e4a')
        box(sign*1.36,.16,3.548,2.62,.24,.067,'554959')
        for y in [.42,2.5]:
            cyl(sign*2.63,y-.13,3.613,.066,.276,K)
        box(sign*.21,1.51,3.637,.28,.11,.08,'a9a0a0')
        for z in [-2.64,-.91,.91,2.64]:box(sign*2.969,1.53,z,.087,3.06,.144,'5d5361')
        box(sign*2.977,2.73,1.24,.148,.49,1.45,M)
        for k in range(4):box(sign*3.057,2.58+.1*k,1.24,.072,.036,1.32,'978986')
    box(0,3.09,3.603,1.13,.089,.37,K)
    for k in [-1,1]:
        mound(k*2.24,3.32,2.62,.76,.19,.91,S,8)
    for k in range(7):
        box(k*.93-2.79,1.56,-3.34,.08,3.12,.12,'665957')
    box(0,.35,-3.39,5.93,.7,.08,'5f5963')
    for sign in [-1,1]:
        for j in range(4):box(sign*1.52,1.05+j*.38,-3.39,2.34,.04,.034,'554b55')
    for j in range(3):box(0,3.46,(j-1)*2.11,5.98,.048,.095,'d3dff1')
    box(0,2.46,-3.42,1.25,.47,.12,K)
    for k in range(3):box(0,2.31+k*.14,-3.5,1.2,.056,.09,'8a8280')
    drift(0,0,6.05,7.04,3.23)
    coll(0,3.24,0,6,.34,6.96)
    for k in range(9):
        x=R(-2.87,2.87)
        rod((x,3.32,3.51),(x,3.31-R(.17,.55),3.51),.052,F,5,.008)
    box(0,3.06,3.54,.9,.13,.16,Y if i%2==0 else M)
    if i%2:cyl(-1.6,3.4,-2,.25,.58,M);cyl(-1.6,3.98,-2,.31,.09,S)
    save(name)
name=make('Van')
box(0,1.07,0,2.25,1.3,4.84,'b87e44',True,lip=.1)
box(0,1.92,-.31,2.15,1.19,3.98,'3f526b',True,lip=.12)
for side in [-1,1]:
    for k in [-2.15,-1.47,-.5,.57,1.62]:box(side*1.08,2,k,.085,.96,.092,'d59a52')
    for z in [1.48,-1.51]:
        rod((side*.94,.55,z),(side*1.2,.55,z),.54,K,12)
        rod((side*1.2,.55,z),(side*1.23,.55,z),.27,'827d8a')
    box(.72*side,1.03,2.44,.48,.28,.09,Y)
drift(0,-.31,2.3,4.15,2.47)
drift(0,2.08,2.28,.8,1.66,.14)
box(0,.54,2.46,2.39,.19,.2,M)
box(0,1.04,2.448,.73,.47,.105,K)
for k in range(4):box(0,.89+.1*k,2.513,.666,.045,.044,'95858a')
for s in [-1,1]:
    box(.52*s,2.02,1.698,.89,.73,.039,'587291')
    box(.53*s,1.77,1.731,.69,.048,.048,K)
    box(1.09*s,1.35,-.3,.102,.136,3.99,'d6bc8e')
    box(s*1.111,1.02,.45,.048,.091,.37,K)
    box(s*1.18,1.91,1.38,.29,.085,.098,M)
    box(s*1.32,1.99,1.38,.113,.296,.203,K)
    for z in [1.48,-1.51]:
        rod((s*1.231,.55,z),(s*1.26,.55,z),.136,M)
        for k in range(6):
            a=k*pi/3
            rod((s*1.22,.55+.195*cos(a),z+.195*sin(a)),(s*1.25,.55+.195*cos(a),z+.195*sin(a)),.03,K,6)
    box(.84*s,1.05,-2.438,.211,.452,.053,A)
    box(.84*s,1.18,-2.47,.164,.109,.041,O)
save(name)
name=make('Tyres')
for x,n in [(0,4),(1.2,2)]:
    for j in range(n):
        cyl(x,j*.35,0,.57,.33,K,14)
        cyl(x,j*.35+.09,0,.58,.041,M,14)
    cyl(x,n*.35,0,.51,.06,S)
    cyl(x,n*.35+.06,0,.29,.02,K)
    coll(x,n*.175,0,1.05,n*.35,1.05)
save(name)
name=make('Drums')
for x,z,c in [(0,0,'835147'),(.9,0,'607c87'),(.49,.81,'7f4740')]:
    cyl(x,0,z,.41,1.22,c)
    for y in [.08,.44,.84,1.16]:cyl(x,y,z,.431,.046,M)
    cyl(x,1.21,z,.435,.09,S)
    cyl(x+.186,1.287,z,.094,.035,M,8)
    cyl(x+.186,1.319,z,.069,.021,K,6)
    coll(x,.63,z,.77,1.26,.77)
save(name)
name=make('Marker')
for s in [-1,1]:
    box(3.21*s,2.1,0,.34,4.2,.43,M)
    box(3.21*s,2.25,0,.42,1.22,.55,B)
    box(3.21*s,4.18,0,.48,.41,.58,Y)
    drift(3.21*s,0,.58,.69,4.39,.12)
save(name)
for length in [8,16,24]:
    name=make('Pipe'+str(length))
    for z in [-.74,.74]:
        rod((-length/2,4.4,z),(length/2,4.4,z),.71,'805954',12)
        for x in range(-length//2,length//2,4):
            rod((x,4.4,z),(x+.19,4.4,z),.78,M,12)
        drift(0,z,1*length,1.04,4.96,.21)
    coll(0,4.47,0,length,1.39,2.8)
    for x in [-length*.39,length*.39]:
        box(x,1.86,0,.49,3.72,.6,M,True)
        box(x,3.65,0,.63,.24,3.28,K)
        box(x,.36,0,1,.72,1.2,'87869a')
    save(name)
for w in [4,8,12,16,24,32]:
    name=make('Fence'+str(w))
    for y in [.46,1.75]:box(0,y,0,w,.14,.12,'4b5e69')
    for i in range(w*2):box(-w/2+i*.5,1.04,0,.064,2.08,.075,'496068')
    for i in range(0,w+1,4):
        box(-w/2+i,1,0,.19,2.2,.19,K)
        box(-w/2+i,2.16,0,.27,.15,.28,S)
    coll(0,1,0,w,2,.21)
    save(name)
name=make('Gate')
for i in [-1,1]:
    box(i*1.5,2,0,2.99,4,.32,'536581')
    for j in range(8):box(i*(.12+j*.388),2,.0,.08,4.06,.44,M)
    for j in [-1,1]:
        box(i*1.5,1.93,j*.23,2.91,.54,.07,'f0a935')
        for k in range(5):box(i*1.5+(k-2)*.55,1.93,j*.28,.23,.47,.02,K)
drift(0,0,6.2,.6,4)
save(name)
name=make('Boost')
box(0,.072,0,2.66,.14,2.66,M,lip=.18)
box(0,.17,0,2.38,.11,2.38,'339962',lip=.15)
for z in [-.45,.27]:
    for a in [-1,1]:box(a*.38,.24,z,1,.032,.24,'dcff42!',yaw=-a*.51)
for s in (-1,1):
    for a in (-1,1):
        box(1.11*s,.14,1.1*a,.35,.21,.35,M,lip=.08)
        cyl(1.11*s,.246,1.1*a,.088,.034,O,6)
save(name)
name=make('Anchor')
cyl(0,0,0,.32,.38,M)
cyl(0,.38,0,.135,4.34,'583d65')
cyl(0,1.3,0,.155,.48,O)
rod((-.28,4.45,0),(.28,4.45,0),.43,M,10)
rod((-.33,4.45,0),(.33,4.45,0),.24,'de7eff!',10)
for s in (-1,1):
    rod((0,.73,0),(.54*s,.08,0),.094,M)
    rod((.335*s,4.45,0),(.38*s,4.45,0),.134,K,8)
    rod((.378*s,4.45,0),(.411*s,4.45,0),.073,O,6)
save(name)
name=make('Cable')
rod((0,0,0),(0,0,1),.065,'db74ff!',8)
save(name)
for h,d in [(3.4,8),(5.15,11),(7.16,15),(4.5,10),(3,7),(5.4,12)]:
    for ice in [True,False]:
        name=make(('Slide' if ice else 'Steps')+str(int(h*100)))
        # Walk uphill towards local -Z. Smooth collision under shallow steps.
        angle=atan2(h,d)
        width=4
        coll(0,h/2-.14,0,width,.29,hypot(d,h),0,angle,ice)
        if ice:
            box(0,h/2-.145,0,width,.29,hypot(d,h),I,tilt=angle)
            for i in [-1,1]:box(1.91*i,h/2,0,.18,.37,hypot(d,h),S,tilt=angle)
        else:
            n=round(h/.215)
            for i in range(n):
                y=h*(i+.58)/n
                box(0,y/2,d*(.5-(i+.5)/n),width,y,d/n+.013,'a7a5b4')
                box(0,y,d*(.5-(i+.5)/n),width,.069,d/n+.02,S)
            coll(0,h*.22,-d*.25,width,h*.44,d*.49)
            for sign in [-1,1]:
                box(sign*1.97,h/2+.83,0,.086,.092,hypot(d,h),W,tilt=angle)
                for i in range(5):
                    box(sign*1.97,i*h/4+.37,d*(.5-i/4),.077,.96,.08,M)
        save(name)

# Snow citadel, timber park structures and playground.
name=make('Tower')
cyl(0,0,0,4.16,7.16,'bccdea',20,3.98)
for i in range(10):
    for k in range(16):
        a=(k+.5*(i%2))*pi/8
        brick(4.05*cos(a),.36+i*.716,4.05*sin(a),1.65,.71,.44,pi/2-a)
for k in range(12):
    if k in [0,6]:continue
    a=pi*k/6
    brick(3.9*cos(a),7.8,3.9*sin(a),1.38,1.31,.84,pi/2-a)
    coll(3.9*cos(a),7.8,3.9*sin(a),1.31,1.31,.8,pi/2-a)
cyl(0,7.1,0,4.13,.14,S,24)
for i in range(4):coll(0,3.61,0,7.87,7.22,3.26,i*pi/4)
for k in range(6):
    a=k*pi/3
    box(4.36*cos(a),5.31,4.36*sin(a),.32,1.2,.09,M,yaw=pi/2-a)
flag(0,7.2,2.1,A)
save(name)
for span in [6,10,14]:
    name=make('Wall'+str(span))
    for j in range(6):
        for i in range(span//2):
            brick(-span*.5+1+i*2,.45+j*.9,0,1.998,.9,3.9)
    coll(0,2.7,0,span,5.4,3.9)
    for i in range(span//2):
        for z in [-1.69,1.69]:
            brick(-span*.5+1+i*2,5.93,z,1.04,1.06,.53)
            coll(-span*.5+1+i*2,5.93,z,1,1.05,.5)
    save(name)
name=make('Arch')
for s in [-1,1]:
    for j in range(5):brick(s*3.79,.45+j*.9,0,2.4,.91,3.92)
    coll(s*3.79,2.25,0,2.4,4.5,3.9)
    for z in [-1.69,1.69]:
        for x in [1,3]:brick(x*s,5.93,z,1.04,1.06,.53)
    for j in range(6):
        a=(j+.5)*pi/12
        x=2.62*cos(a)*s
        y=2.34+2.05*sin(a)
        brick(x,y,0,.81,.81,4.15)
    for i in range(3):brick(s*(2.92+i*.8),3.91,0,.86,1.22,3.94)
for i in range(5):brick(-4+i*2,4.95,0,2,.9,3.94)
coll(0,4.82,0,5.2,1.16,3.91)
for s in [-1,1]:
    coll(s*2.35,3.53,0,.52,1.59,3.91)
    coll(s*1.89,3.92,0,.49,.79,3.91)
    for z in [-2,2]:
        box(s*3.11,2.41,z,.43,.74,.34,Y,lip=.08)
save(name)
name=make('Pavilion')
cyl(0,0,0,4.35,.24,'91654b',8)
coll(0,.1,0,8,.21,8)
for i in range(8):
    a=pi/8+i*pi/4
    x,z=3.78*cos(a),3.78*sin(a)
    box(x,2.24,z,.3,4.44,.3,W,True)
    box(x,3.85,z,.39,.45,.39,Y)
    box(x,.49,z,.55,.49,.55,'66414a',lip=.053)
    box(x,3.54,z,.55,.17,.55,T)
    for turn in [-1,1]:
        b=a+turn*pi/4
        rod((x,3.24,z),(.64*x+1.36*cos(b),4.19,.64*z+1.36*sin(b)),.112,W,6)
    if i%2==0:
        t=a+pi/8
        for y in [.56,1.23]:box(3.49*cos(t),y,3.49*sin(t),2.95,.15,.18,T,yaw=pi/2-t)
        coll(3.49*cos(t),.67,3.49*sin(t),2.95,1.34,.19,pi/2-t)
        for k in range(1,7):
            b=a+k*pi/28
            cyl(3.57*cos(b),.58,3.57*sin(b),.055,.66,W,5)
cyl(0,4.28,0,4.97,.25,W,8)
cyl(0,4.52,0,5.04,2.16,S,8,.19)
cyl(0,6.65,0,.11,.73,M)
coll(0,4.43,0,9,.29,9)
save(name)
for rank,c in enumerate([A,B,'efba37']):
    name=make('Play'+str(rank))
    for x in [-1.74,1.74]:
        for z in [-1.74,1.74]:box(x,3,z,.29,6,.29,T,True)
        if (rank==1 and x<0) or (rank==2 and x>0):
            for k in range(7):box(x,3.63,(k-3)*.51,.114,1.08,.12,c)
            box(x,4.18,0,.19,.15,3.62,c)
            coll(x,3.59,0,.16,1.19,3.6)
    box(0,2.83,0,3.8,.34,3.82,W,True)
    box(0,6,0,4.28,.25,4.28,c,True)
    cyl(0,6,0,3.15,2.2,c,4,.09)
    cyl(0,6.61,0,2.38,1.66,S,4,.07)
    for x in [-1.74,1.74]:
        for z in [-1.74,1.74]:
            box(x,2.57,z,.47,.29,.47,c,lip=.044)
            box(x,5.68,z,.44,.54,.44,W,lip=.041)
            box(x,.3,z,.41,.62,.41,M,lip=.04)
            rod((x,4.98,z),(x*.49,5.91,z),.102,W,6)
    flag(0,8.24,0,c)
    save(name)
name=make('Rope')
box(0,2.84,0,8.2,.31,2.1,T,True)
for s in [-1,1]:
    for i in range(17):
        rod((i*.5-4,2.98,s),(i*.5-4,3.89+.02*(i*.5-4)**2,s),.04,A,5)
    for y in [3.15,3.52,3.92]:
        for i in range(-4,4):rod((i,y+.02*i*i,s),(i+1,y+.02*(i+1)**2,s),.04,A,6)
    coll(0,3.5,s,8,1,.08)
save(name)
name=make('Lookout')
for x in [-1.84,1.84]:
    for z in [-1.84,1.84]:
        box(x,2.03,z,.32,4.06,.32,W,True)
    for y in [3.42,4.05]:
        box(x,y,0,.2,.17,3.98,T)
    coll(x,3.58,0,.2,1.16,4)
    rod((x,.2,-1.7),(x,2.8,1.7),.12,T,4)
    rod((x,.2,1.7),(x,2.8,-1.7),.12,T,4)
    drift(x,0,.25,4,4.14,.11)
box(0,2.8,0,4.15,.33,4.15,T,True)
drift(0,0,4.2,4.21,2.94,.1)
save(name)
name=make('Tube')
for i in range(8):
    a=pi/4*i
    x,z=cos(a)*1.58,sin(a)*1.58
    box(0,4.58+x,z,8.26,1.35,.18,'e2a72a',tilt=a-pi/2)
    coll(0,4.58+x,z,8.26,1.35,.18,0,a-pi/2)
for j in range(-3,4,2):
    for i in range(12):
        a=pi*i/6
        rod((j,4.58+1.69*cos(a),1.69*sin(a)),(j,4.58+1.69*cos(a+pi/6),1.69*sin(a+pi/6)),.075,W,6)
save(name)
name=make('Swing')
for s in [-1,1]:
    for i in [-1,1]:
        rod((s*3,0,i*1.39),(s*3,3.8,0),.108,A)
        rod((s*1.26+i*.46,.74,.04),(s*1.26+i*.46,3.76,0),.034,K)
    box(s*1.26,.69,.04,1.09,.16,.63,'f9ba37')
    coll(3*s,1.65,0,.19,3.33,1.65)
rod((-3.2,3.84,0),(3.2,3.84,0),.137,B)
save(name)
name=make('Hoop')
box(0,1.89,0,.15,3.78,.15,M,True)
box(0,3.38,0,2.25,1.5,.16,'e0d6ce',True)
box(0,3.41,.1,.96,.78,.04,A);box(0,3.41,.13,.8,.63,.03,S)
for i in range(12):
    a=i*pi/6
    rod((.41*cos(a),3.03,.54+.41*sin(a)),(.41*cos(a+pi/6),3.03,.54+.41*sin(a+pi/6)),.053,A,6)
save(name)
name=make('Court')
box(0,.006,0,16,.014,26,'8d98ac')
for z in [-12,0,12]:box(0,.018,z,14,.01,.11,S)
for x in [-7,7]:box(x,.018,0,.11,.01,24,S)
for j in range(32):
    a=j*pi/16
    box(2.74*cos(a),.019,2.74*sin(a),.55,.011,.11,S,yaw=pi/2-a)
save(name)
name=make('Target')
for k in range(4):
    a=pi*k/2
    box(8*cos(a),.044,8*sin(a),16,.045,.124,'ffca57!',yaw=pi/2-a)
    for z in [-.4,.4]:
        b=a+z
        box(8*cos(a)-4*sin(a)*z,.055,8*sin(a)+4*cos(a)*z,.61,.05,.22,'fff7bb!',yaw=pi/2-a)
save(name)
name=make('Pennant')
flag(0,0,0,A);cyl(0,0,0,.38,.27,M)
save(name)
name=make('Floe')
box(0,-.045,0,7,.14,9.12,'87c5e1','ice')
for i in range(17):
    box(R(-2.87,2.87),.029,R(-3.92,3.92),R(.06,.94),.007,.036,'cceaf6',yaw=R(0,3))
save(name)
# Ploughed snow pushed against the blind ends of the garage rows.
def snow_cut(height,depth,track):
    rows=12
    pts=[];faces=[]
    for j in range(rows+1):
        t=j/rows
        y=t*height
        z=depth*(.5-t)
        edge=1.98 if track else 1.53
        for sign in [-1,1]:
            toe=edge+.63*y+R(.12,.48)
            ridge=edge+R(.04,.31)
            if j==0:y=-.06
            profile=[(0,y),(edge-.28,y+R(.015,.07)),(ridge,y+R(.08,.27)),
                     (ridge+(toe-ridge)*.64,y*.55+R(.01,.22)),(toe,-.06)]
            for k,(x,h) in enumerate(profile):
                pts.append((sign*x,h-(.14 if track else .0),z+(R(-.26,.26) if k>2 else 0)))
                i=len(pts)-1
                if k and j:faces.extend([[i-11,i-10,i],[i-11,i,i-1]])
    shape(pts,faces,S,(0,-height,0))
    for sign in [-1,1]:
        for j in range(10):
            t=R(.02,.94)
            mound(sign*(edge+.68*height*t),-.08,depth*(.5-t),R(.46,.93),R(.28,.65),R(.44,1.08),S,7)
    if not track:
        # Keep the compressed centre smooth and retain some snow along each flank.
        coll(0,height/2-.14,0,3.54,.26,hypot(depth,height),0,atan2(height,depth))
        for j in range(8):
            t=j/8
            for sign in [-1,1]:
                h=t*height
                if j:coll(sign*1.94,h*.42,depth*(.5-t)-.5,.87,h*.84,1)
                if j>2:coll(sign*2.7,h*.24,depth*(.5-t)-.5,.72,h*.48,1)
                if j%2==1:
                    mound(sign*R(1.13,1.53),h-.15,(.5-t)*depth,R(.29,.55),.28,R(.34,.61),S,7)
        coll(0,.78,-2,3.48,1.56,4)

name=make('PloughBank')
snow_cut(3.41,8,False)
save(name)

# Steel stringers and supported landings. Local -Z goes uphill.
def walkway(name,height,depth,school):
    make(name)
    w=2.24
    landing=1.84
    middle=1.52 if school else 0
    run=(depth-landing-middle)/(2 if school else 1)
    rises=2 if school else 1
    rise=height/rises
    yellow='e7a339' if not school else 'b24d3a'
    steel='49586b'
    def post(x,y,z):
        box(x,y+.51,z,.065,1.06,.065,steel)
    def deck(z,top,length):
        box(0,top-.17,z,w,.24,length,steel)
        drift(0,z,w+.02,length,top-.05,.055)
        coll(0,top-.12,z,w,.24,length)
        for side in (-1,1):
            x=side*(w*.5-.07)
            if top<height or side==1:
                for dy in [.48,1.04]:
                    box(x,top+dy,z,.073,.065,length,yellow if dy>1 else M)
            for pz in [z-length/2+.1,z+length/2-.1]:
                post(x,top,pz)
                box(x,top*.5-.1,pz,.14,top-.2,.14,steel,True)
                box(x,.19,pz,.39,.38,.39,'918c92')
                box(x,top-.41,pz,.22,.46,.22,M)
                if school and side<0:
                    for y in [2.91,top-.24]:box(x-.15,y,pz,.5,.18,.18,M)
            rod((x,.4,z-length/2+.1),(x,top-.35,z+length/2-.1),.064,M,6)
    for flight in range(rises):
        start=depth*.5-flight*(run+middle)
        base=rise*flight
        z=start-run*.5
        a=atan2(rise,run)
        coll(0,base+rise/2-.105,z,w,.24,hypot(run,rise),0,a)
        n=round(rise/.205)
        for i in range(n):
            t=(i+.5)/n
            pz=start-run*t
            y=base+rise*t
            box(0,y-.045,pz,w,.09,run/n+.02,steel)
            box(0,y+.016,pz,w-.05,.034,run/n*.93,'c7d4e4')
            box(0,y-.038,pz+run/n/2,w,.052,.03,yellow)
        for side in [-1,1]:
            x=side*(w*.5-.07)
            for dy in [-.145,.48,1.04]:
                box(x,base+rise/2+dy,z,.1,.23 if dy<0 else .071,hypot(run,rise),yellow if dy>1 else M,tilt=a)
            for i in range(6):
                post(x,base+rise*i/5,start-run*i/5)
            if not school:
                box(x,rise/4,z,.15,rise/2,.15,steel,True)
                box(x,.21,z,.39,.42,.39,'938d92')
        length=landing if flight==rises-1 else middle
        deck(start-run-length/2,base+rise,length)
    if school:
        for dy in [.48,1.04]:box(0,height+dy,-depth*.5,w,.075,.075,yellow if dy>1 else M)
    save(name)
walkway('FireEscape',7.16,12.6,True)
walkway('ServiceDeck',5.16,9,False)

# Twin insulated supply and return lines. The centreline is in school-yard coordinates.
def mains(name,points,supports,drop=False):
    make(name)
    path=[Vector((x,4.4,z)) for x,z in points]
    for sign in [-1,1]:
        prev=None
        for i,(a,b) in enumerate(zip(path,path[1:])):
            tangent=(b-a).normalized()
            normal=Vector((-tangent.z,0,tangent.x))
            offset=normal*.74*sign
            start=a+offset+(tangent*2 if i else Vector())
            end=b+offset-(tangent*2 if i<len(path)-2 else Vector())
            if prev:
                # The two pipes have different bend radii around the same corner.
                centre=a+2*(tangent-last)
                inlet=prev-centre
                outlet=start-centre
                for j in range(1,9):
                    angle=j*pi/16
                    p=centre+inlet*cos(angle)+outlet*sin(angle)
                    rod(prev,p,.723,'966654',12)
                    rod(prev+Vector((0,.62,0)),p+Vector((0,.62,0)),.18,S,8)
                    prev=p
            rod(start,end,.71,'825451',12)
            length=(end-start).length
            mid=(start+end)*.5
            yaw=atan2(-tangent.z,tangent.x)
            box(mid.x,5.055,mid.z,length, .212,1.02,S,yaw=yaw,lip=.08)
            for k in range(math.ceil(length/4)+1):
                joint=start.lerp(end,k/math.ceil(length/4))
                rod(joint-tangent*.086,joint+tangent*.086,.761,M,12)
                rod(joint-tangent*.035,joint+tangent*.035,.775,'a18a77',12)
            if i==0:
                rod(start,start+tangent*.36,.87,K,12)
                rod(start+tangent*.36,start+tangent*.5,.809,O,12)
            if sign==1:
                centre=(a+b)*.5
                coll(centre.x,4.47,centre.z,(a-b).length,1.38,2.88,yaw)
                if i:coll(a.x,4.47,a.z,2.04,1.38,2.04)
            prev=end
            last=tangent
        if drop:
            cyl(end.x,3.56,end.z,.72,.84,'825451')
            cyl(end.x,3.97,end.z,.85,.23,M)
        else:
            rod(end-tangent*.4,end,.86,K,12)
            rod(end-tangent*.54,end-tangent*.4,.81,O,12)
    # Replace the glazing behind each connection with a louvred utility panel.
    for x,z,face in ([(15,-17.5,1)] if drop else [(18.33,-30.5,-1),(-5.33,-26,-1)]):
        box(x,5.13,z+face*.15,3.2,3.19,.47,'57515b')
        for j in range(7):
            box(x,5.45+j*.17,z+face*.42,2.93,.085,.12,M)
        drift(x,z+face*.18,3.46,.75,6.73,.14)
    for x,z,across in supports:
        a=pi/2 if across else 0
        box(x,1.86,z,.45,3.72,.56,M,True)
        box(x,.34,z,.81,.68,.94,'90909b')
        box(x,3.58,z,.5,.24,3.34,K,yaw=a)
        for side in [-1,1]:
            rod((x,2.36,z),(x+side*1.35*sin(a),3.56,z+side*1.35*cos(a)),.12,M,6)
    save(name)
mains('SchoolMains',[(18.33,-30.35),(18.33,-40),(-5.33,-40),(-5.33,-25.85)],
      [(16,-40,False),(6,-40,False),(-3,-40,False),(-5.33,-29,True)])
mains('CourtMains',[(15,-17.65),(15,12),(-24,12),(-24,21)],
      [(15,-14,True),(15,-5,True),(15,6,True),(11,12,False),(3,12,False),(-6,12,False),(-17,12,False),(-24,15,True)],True)

# At the fort the two runs return underground on either side of the service road.
name=make('ReturnBend')
for z in [-.74,.74]:
    previous=(0,4.4,z)
    for i in range(1,9):
        a=i*pi/16
        point=(1.46*sin(a),2.94+1.46*cos(a),z)
        rod(previous,point,.726,'815950',12)
        previous=point
    cyl(1.46,0,z,.71,2.94,'805954')
    for y in [.49,2.74]:cyl(1.46,y,z,.79,.19,M)
box(1.46,.23,0,1.88,.46,3.36,'888490',lip=.09)
coll(1.46,2.,0,1.48,4.,2.88)
coll(.51,4.4,0,1.02,1.38,2.88)
save(name)

# Existing ice runs need an embankment or a trestle underneath them.
for h,d in [(3.4,8),(7.16,15)]:
    name=make('Slide'+str(int(h*100)))
    a=atan2(h,d)
    box(0,h/2-.145,0,4,.29,hypot(d,h),I,'ice',tilt=a)
    for side in [-1,1]:
        box(side*1.91,h/2,0,.18,.37,hypot(d,h),S,tilt=a)
    if h<4:
        snow_cut(h,d,True)
        coll(0,.78,-2,3.7,1.56,4)
    else:
        for i in range(1,6):
            z=d*(.5-i/5)+.28
            top=h*(.5-z/d)-.36
            box(0,top-.12,z,3.96,.28,.26,M)
            for s in [-1,1]:
                x=s*1.68
                box(x,top/2,z,.24,top,.26,'755852',True)
                box(x,.25,z,.48,.5,.5,'918c92')
                rod((x,top-.18,z),(s*.32,max(.11,top-1.6),z),.105,W,6)
    save(name)
# Preserve the old editor pieces as timber modules for existing user maps.
# These objects are never spawned automatically in the live neighbourhood.
for rise,depth in [(3.4,8),(5.15,11),(7.16,15)]:
    name=make("Pallets"+str(round(rise*100)))
    count=round(depth)
    for j in range(count):
        y=rise*(j+1)/count
        z=depth*.5-j-.5
        for sign in [-1,1]:
            box(1.45*sign,(y-.18)*.5,z,.2,y-.18,.23,W)
            box(1.45*sign,y-.15,z,.26,.18,.99,T)
        for k in [-1,0,1]:
            box(0,y-.045,z+k*.33,3.6,.09,.311,T if k else W)
        if j:rod((-1.43,y-.19,z),(1.43,.1,z),.091,W,6)
    save(name)
# Fort landings open on the courtyard side only. Keep the outer parapet.
name=make('WallLanding')
for j in range(6):
    for x in range(-4,5,2):brick(x,.45+j*.9,0,1.998,.9,3.9)
coll(0,2.7,0,10,5.4,3.9)
for x in range(-4,5,2):
    for z in [-1.69,1.69]:
        if z>0 and abs(x)<3:continue
        brick(x,5.93,z,1.04,1.06,.53)
        coll(x,5.93,z,1,1.05,.5)
save(name)
# Compact heat exchanger house at the northern branch of the boiler mains.
name=make('HeatExchange')
box(0,3.49,0,11,6.98,9,'916253',True)
box(0,7.07,0,11.38,.18,9.38,S,True)
for x in [-4.7,0,4.7]:
    box(x,3.49,4.56,.34,6.98,.32,'b68067')
for x in [-2.32,2.32]:
    box(x,1.65,4.54,3.62,3.3,.16,M)
    for k in range(9):box(x,.26+.34*k,4.64,3.48,.28,.09,'506176')
    box(x,4.95,4.54,3.62,1.88,.16,K)
    for k in range(4):box(x-1.29+.86*k,4.95,4.65,.73,1.65,.09,L)
    box(x,3.71,4.96,4.04,.18,1.01,M)
    drift(x,4.96,4.1,1.04,3.8,.13)
for x in [-5.5,5.5]:
    for z in [-3,0,3]:
        box(x,3.42,z,.28,6.84,.32,'ae7860')
    for z in [-1.5,1.5]:
        box(x,4.3,z,.18,2,2.25,K)
        for k in range(8):box(x,3.46+.24*k,z,.26,.12,2.16,M)
save(name)
(out/'bodies.json').write_text(json.dumps(library))
bpy.ops.wm.save_as_mainfile(filepath=str(root/'Tools/source/District.blend'),compress=True)
print('DISTRICT',len(library),'Blender meshes')
