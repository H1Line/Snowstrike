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
                box(sign*R(.31,.67),h+.04,(.5-t)*depth,R(.1,.24),.012,R(.26,.86),'d6e5f4',tilt=atan2(height,depth))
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
    for x,z,across in supports:
        a=pi/2 if across else 0
        box(x,1.86,z,.45,3.72,.56,M,True)
        box(x,.34,z,.81,.68,.94,'90909b')
        box(x,3.58,z,.5,.24,3.34,K,yaw=a)
        for side in [-1,1]:
            rod((x,2.36,z),(x+side*1.35*sin(a),3.56,z+side*1.35*cos(a)),.12,M,6)
    save(name)
mains('SchoolMains',[(19,-30.35),(19,-37),(-7,-37),(-7,-25.85)],
      [(16,-37,False),(6,-37,False),(-4,-37,False),(-7,-29,True)])
mains('CourtMains',[(15,-17.65),(15,12),(-24,12),(-24,21)],
      [(15,-14,True),(15,-5,True),(15,6,True),(11,12,False),(3,12,False),(-6,12,False),(-17,12,False),(-24,15,True)],True)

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
