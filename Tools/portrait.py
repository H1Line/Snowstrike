"""Draw the Winter expressions in head UV space, in Player/expression.gd order."""
import numpy as np
from PIL import Image, ImageDraw

def render(dest,grain):
    # The cylinder projects one texel wider than it is tall near the nose.
    y,x=np.mgrid[:512,-512:512]
    def spot(cx,cy,w,h):
        return np.exp(-((x-cx)/w)**2-((y-cy)/h)**2)
    def mix(a,b,t):
        return a+(np.array(b)-a)*np.clip(t,0,1)[...,None]
    hue=mix(np.array([199.,110.,84.]),[255,195,139],spot(-5,297,294,275))
    hue=mix(hue,[246,112,90],.59*(spot(101,343,49,32)+spot(-101,343,49,32)))
    hue=mix(hue,[154,73,71],.38*np.clip((y-404)/80,0,1))
    canvas=Image.fromarray((hue+grain[...,None]*.16).clip(0,255).astype('uint8'))
    pen=ImageDraw.Draw(canvas)
    flip=1

    def path(ink,*nodes):
        # A six-number segment gives two controls and an endpoint for a cubic.
        line=[]
        for pt in nodes:
            if len(pt)==2:
                line.append(pt)
                continue
            x0,y0=line[-1]
            a,b,c,d,e,f=pt
            for i in range(1,21):
                t=i/20
                u=1-t
                line.append((u**3*x0+3*u*u*t*a+3*u*t*t*c+t**3*e,
                             u**3*y0+3*u*u*t*b+3*u*t*t*d+t**3*f))
        pen.polygon([(512+flip*i,j) for i,j in line],fill='#'+ink)

    def dot(ink,x,y,rx,ry):
        x=512+flip*x
        pen.ellipse((x-rx,y-ry,x+rx,y+ry),'#'+ink)

    # The little forelock and sideburns are printed on the sphere.
    path('502838',(-512,88),(512,88),(512,398),(332,391),(252,358),(268,381),
         (190,309),(199,342),(147,281),(144,298),(105,212),(112,242),(64,187),
         (16,198),(42,175),(-61,205),(-44,185),(-107,241),(-99,214),
         (-143,282),(-138,264),(-184,339),(-178,301),(-237,355),
         (-223,331),(-315,394),(-512,398))
    path('743638',(-219,200),(-49,166),(-103,196),(-138,247),(-125,212),(-190,271))
    path('743638',(82,177),(192,222),(240,276),(151,228),(157,255))
    for flip in [-1,1]:
        for a,b,r in [(84,341,3),(102,332,2.4),(113,351,2),(94,354,2)]:
            dot('9a503b',a,b,r,r*1.6)
    base=canvas
    ink='2a1c2b'
    poses=[('rest',0,0),('rest',1,0),('rest',2,0),('glance',0,-16),
           ('glance',0,16),('smile',0,0),('grin',0,0),('grin',2,0),
           ('focus',0,0),('tense',0,0),('throw',0,0),('ouch',2,0),
           ('surprise',0,0),('focus',1,0),('focus',2,0),('smile',1,0)]
    atlas=Image.new('RGB',(1536,1024))
    for i,(mode,blink,gaze) in enumerate(poses):
        canvas=base.copy()
        pen=ImageDraw.Draw(canvas)
        focus=mode in ('focus','tense','throw')
        for flip in [-1,1]:
            if blink==2:
                if mode=='ouch':
                    path(ink,(10,291),(76,253),(36,290),(84,308),(67,314),(11,298))
                elif mode=='grin':
                    path(ink,(9,300),(23,248,67,245,88,296),(68,275,37,258,9,306))
                else:
                    path(ink,(8,280),(27,307,64,307,89,276),(79,313,22,319,8,280))
            else:
                lift=17 if mode in ('smile','grin') else 0
                top=213 if mode=='surprise' else 222
                if focus:top=244
                if blink:top=271
                path('fff8e9',(0,284),(1,top+17,21,top-5,46,top),
                     (81,top,98,256,95,291),
                     (93,337-lift,71,350-lift,44,349-lift),
                     (13,349-lift,-3,318-lift,0,284))
                dot(ink,28+flip*gaze,287-lift*.45+(9 if mode=='glance' else 0),7,12)
            if focus:
                end=254 if mode=='tense' else 244
                path('442230',(5,end),(11,end-18),(79,208),(87,216),(28,end-2),(10,end+5))
            elif mode=='glance' and flip*gaze>0:
                path('542637',(14,222),(29,194,61,195,79,207),(55,203,32,211,14,229))
            elif mode=='ouch':
                path('542637',(8,235),(21,216),(78,249),(41,241),(21,233))
        flip=1
        if mode in ('grin','smile'):
            low=420 if mode=='grin' else 403
            path(ink,(-39,363),(-23,369,14,369,40,360),(31,low+16,-28,low+15,-39,363))
            path('ea605c',(-20,low-16),(-15,low-26,9,low-27,15,low-12),
                 (3,low-4,-11,low-5,-20,low-16))
        elif mode in ('throw','surprise'):
            dot(ink,1,382,14 if mode=='throw' else 10,20)
        elif mode in ('tense','ouch'):
            path(ink,(-37,390),(-14,348,24,355,36,384),(19,379,-21,378,-37,390))
            path('ffefd7',(-24,379),(-10,362,14,365,25,377),(9,374,-8,374,-24,379))
        elif mode=='focus':
            path(ink,(-31,382),(-2,376,12,375,30,379),(22,386,-8,383,-31,387))
        elif mode=='glance':
            dot(ink,gaze,380,10,7)
        else:
            path(ink,(-32,371),(-11,388,14,386,36,363),(24,392,-14,399,-32,371))
        if i==0:canvas.save(dest/'PlayerHead.png')
        atlas.paste(canvas.crop((320,184,704,440)),(384*(i%4),256*(i//4)))
    atlas.save(dest/'Expressions.png')
