"""Generate eight original repeatable surface studies and matching tangent/ORM maps.
Run with NumPy and Pillow. No source artwork or third-party texture files required.
"""
from pathlib import Path
import numpy as np
from PIL import Image

dest=Path(__file__).resolve().parents[1]/'Assets/paint'
rng=np.random.default_rng(98)
N=480
y,x=np.mgrid[:N,:N]/N
def field(nx,ny):
    grid=rng.uniform(-1,1,(ny,nx))
    ix,iy=(x*nx).astype(int),(y*ny).astype(int)
    a=x*nx-ix
    b=y*ny-iy
    a*=a*(3-2*a)
    b*=b*(3-2*b)
    def row(j):return grid[j,ix]*(1-a)+grid[j,(ix+1)%nx]*a
    return row(iy)*(1-b)+row((iy+1)%ny)*b
def sat(a):return np.clip(a,0,1)
def smooth(a):
    a=sat(a)
    return a*a*(3-2*a)
def grain():
    return .49*field(5,5)+.28*field(14,14)+.15*field(27,27)+.08*field(81,81)
def rgb(a):return np.repeat(np.broadcast_to(a,x.shape)[...,None],3,axis=-1)
layers=[]
def coat(value,height,roughness,metal=0,cavity=1,tone=(1,1,1)):
    du=np.roll(height,1,axis=1)-np.roll(height,-1,axis=1)
    dv=np.roll(height,-1,axis=0)-np.roll(height,1,axis=0)
    n=np.stack((du,dv,np.ones_like(du)),axis=-1)
    n=.5+.5*n/np.linalg.norm(n,axis=-1,keepdims=True)
    orm=np.stack(np.broadcast_arrays(cavity,roughness,metal,x),axis=-1)[:,:,:3]
    layers.append([rgb(value)*tone,n,orm])

g=grain()
# Fresh snow. A few shallow wind ridges, never glitter.
drift=field(6,19)+g
coat(.92+.047*g+.025*(drift>.52),.31*g+.13*drift,.85+.08*g,tone=(.976,.992,1))
# Limewashed brick, rounded corners and a narrow pale upper bevel on each course.
def masonry(cols,rows,stone):
    u=x*cols+field(13,11)*.016
    v=y*rows+field(11,12)*.032
    j=np.floor(v).astype(int)
    u+=.5*(j%2)
    a,b=u%1,v%1
    noise=rng.uniform(-1,1,(rows,cols))[j%rows,np.floor(u).astype(int)%cols]
    dx=np.minimum(a,1-a)*rows/cols
    dy=np.minimum(b,1-b)
    radius=.108 if stone else .079
    chamfer=radius-np.hypot(np.maximum(0,radius-dx),np.maximum(0,radius-dy))
    h=smooth((chamfer-.015+g*.021)/(radius-.016))
    highlight=np.exp(-((b-.087)/.029)**2)*h
    pigment=.89+noise*.064+g*.046+.065*highlight-.039*b
    coat(.62+(pigment-.62)*h,h*1.12+.19*g,.89-.09*h+.08*g,0,.79+.21*h,
         (.981,.995,1) if stone else (1,.979,.945))
masonry(5,10,False)
# Painted timber. Flow lines sweep around a small number of knots.
warp=field(7,14)*.005+field(3,8)*.008
rings=np.zeros_like(x)
for a,b in [(.22,.31),(.68,.57),(.46,.933),(.85,.08)]:
    dx,dy=(x-a+.5)%1-.5,(y-b+.5)%1-.5
    k=np.hypot(dx*8,dy*22)
    warp+=dy*.79*np.exp(-k*k)
    rings+=np.cos(k*11)*np.exp(-k*k*1.8)
v=(y+warp)*8
t=np.minimum(v%1,1-v%1)
ridge=smooth((t-.009)/.042)
lines=np.sin((y-warp)*np.pi*96+field(4,41)*1.8)
strand=sat((lines-.7)*3.)*sat(.45+field(11,19))
wood=.88+g*.066-.095*strand-.18*rings+.055*field(3,44)+.05*np.cos(v*np.pi)
coat(.56+ridge*(wood-.56),.74*ridge-.13*strand-.26*rings,.78+.07*g,0,.74+.26*ridge,(1,.985,.953))
masonry(4,5,True)
# Baked enamel and exposed steel. Scuffs break through to the undercoat only in islands.
scratch=smooth((field(6,83)+field(9,18)-1.51)*4.)
chip=smooth((grain()-.56)*10)
coat(.927+.051*g+.054*scratch-.12*chip,.21*g-.38*chip-.12*scratch,
     .50+.15*g+.16*chip,.12+.59*chip,.98-.08*chip)
brushed=field(4,94)
coat(.89+.054*g+.028*brushed+.09*scratch,.15*g+.025*brushed-.21*scratch,.44+.16*g-.15*scratch,.76+.12*g)
# Boughs, wool and rubber, then translucent-looking blue ice and glazing.
fold=field(14,5)*.51+g
coat(.88+.079*fold+.026*(fold>.41),.52*fold,.94+.05*g,0,.966+.033*g)
streak=np.sin((x+y*2)*np.pi*6+g*1.35)
coat(.91+.034*g+.053*smooth((streak-.7)*4),.15*g,.27+.064*g,.028,1,(.96,.989,1))
for j,name in enumerate(['SurfaceColor','SurfaceNormal','SurfaceORM']):
    def tile(p):
        return np.pad((sat(p[j])*255+.5).astype('uint8'),((16,16),(16,16),(0,0)),mode='wrap')
    data=np.vstack([np.hstack([tile(p) for p in layers[k:k+4]]) for k in (0,4)])
    Image.fromarray(data).save(dest/(name+'.png'))
