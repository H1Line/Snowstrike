"""Courtyard street furniture, in metres. Forward is -Z."""
# A parked, snow-covered minibus. Same collision envelope on both sides.
for i,paint in enumerate([37,26]):
 box(0,0,.428,0,2.28,.222,6.14,.19)
 box(paint,0,.857,0,2.326,.923,6.43,.216)
 box(22,0,1.706,0,2.283,.922,6.318,.192)
 box(4,0,2.221,0,2.365,.218,6.499,.24)
 box(4,0,2.36,.211,2.199,.146,5.971,.207)
 for j in [-1,1]:
  box(1,0,1.717,j*3.179,1.967,.686,.108,.043)
  box(45,0,1.725,j*3.247,1.872,.581,.044)
  box(22,0,1.706,j*3.276,.066,.671,.045)
  box(1,0,.539,j*3.224,2.304,.173,.155,.066)
  box(15,0,.914,j*3.217,1.008,.343,.076)
  for k in [-1,1]:
   box(5 if j<0 else 6,k*.786,.925,j*3.22,.291,.241,.077,.037)
   tube(0,j*1.059,.417,2.117*k,.854,.313,.854,12,1,'x')
   tube(2,j*1.21,.417,2.117*k,.487,.068,.487,10,1,'x')
   tube(1,j*1.25,.417,2.117*k,.281,.036,.281,8,1,'x')
  for k in range(5):
   z=(k-2)*1.163
   box(1,j*1.134,1.718,z,.088,.737,1.082)
   box(45,j*1.181,1.729,z,.029,.609,.967)
   box(18,j*1.2,1.969,z,.014,.1,.954)
  box(22,j*1.174,1.168,0,.036,.075,5.994)
  box(0,j*1.172,.823,-1.732,.032,.822,.046)
  box(2,j*1.19,1.074,-1.576,.04,.055,.232)
 save('van'+str(i))
# Bare birches. Paired fork shapes, light bark and uneven snow loads.
for i in range(2):
 for k in range(7):
  p=(.027*k,.81*k,0)
  link(21,p,(.027*(k+1),.81*(k+1),0),.142-k*.012,.13-k*.012)
  link(1,p,(.027*k,.81*k+.119,0),.148-k*.012,.141-k*.012)
 for k in range(11):
  a=k*2.39+i
  x=(2.19-k*.108)*cos(a);z=(2.19-k*.108)*sin(a)
  y=1.99+k*.336
  link(23,(.087,y,0),(x,y+1.57,z),.084,.022,6)
  link(4,(.08+x*.37,y+.708,z*.37),(x,y+1.62,z),.078,.019,6)
  link(1,(x*.61,y+.96,z*.61),(x*.59+.37,y+1.986,z*.78),.039,.016,5)
  if k%2==0:ball(44,x*.67,y+1.162,z*.69,.761,.266,.569,7)
 save('birch'+str(i))
# Rink lights and sheltered passage under the roofs.
for j in [-1,1]:
 for z in [-2.49,2.49]:
  tube(14,j*2.714,1.411,z,.215,2.822,.211,6)
 box(14,j*2.71,1.334,0,.531,2.667,5.212)
 for k in range(9):box(42,j*2.71,.122+.281*k,0,.558,.239,5.23)
 box(26,0,2.61,j*2.709,5.96,.586,.107)
 box(28,0,2.297,j*2.491,2.37,.075,.132)
box(4,0,2.9,0,6.126,.174,5.57)
save('arch')
# Children's wooden snow slide. The deck is open to both ramps.
box(14,0,.967,0,3.988,1.933,3.916)
for j in [-1,1]:
 for k in range(6):box(37,0,.188+.325*k,j*1.955,4.024,.306,.113)
 for k in [-1,1]:box(26,k*1.777,1.02,j*1.971,.193,2.04,.186)
box(4,0,2.032,0,4,.216,4,.088)
save('slidebase')
# Winter courtyard swing set, behind the perimeter.
for j in [-1,1]:
 for k in [-1,1]:link(37,(j*2,0,k*1.265),(j*2,3.444,0),.091)
 for k in [-1,1]:link(1,(j*.99+k*.401,.612,0),(j*.99+k*.401,3.381,0),.024)
 box(26,j,.593,0,1.052,.137,.546)
 box(4,j,.687,0,1.073,.093,.534)
link(37,(-2.27,3.444,0),(2.27,3.444,0),.113)
save('swings')
# Enamel hockey boards with a wooden kick plate.
for i,w in enumerate([8,3.04]):
 box(21,0,.562,0,w,1.066,.223)
 box(37,0,1.046,0,w,.109,.246)
 box(11,0,.089,0,w,.177,.239)
 for k in range(int(w/2)+1):
  box(2,(k/max(1,int(w/2))-.5)*(w-.055),.577,0,.053,.843,.241)
 save('board'+str(i))