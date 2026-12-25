"""Original procedural Foley. No samples or additional dependencies."""
from pathlib import Path
import math,random,struct,wave
folder=Path(__file__).resolve().parents[1]/'Assets'/'audio'
folder.mkdir(exist_ok=True)
random.seed(98)
rate=22050
def make(name,length,start,end,noise,attack=.006,decay=3,tone=0.0,cut=.37):
 buf=bytearray();low=0;ph=0
 for i in range(int(length*rate)):
  t=i/rate;u=t/length
  low+=cut*(random.uniform(-1,1)-low)
  ph+=math.tau*(start+(end-start)*u**.64)/rate
  wavelet=math.sin(ph)+.25*math.sin(2.01*ph)
  v=(1-noise)*wavelet+noise*low*2
  if tone:v+=.22*math.sin(t*math.tau*tone)
  v*=min(1,t/attack)*(1-u)**decay
  if name=='wind':v=low*.97*(.64+.23*math.sin(math.tau*u*3)+.13*math.sin(math.tau*u*5))*min(1,t*3,(length-t)*3)
  buf+=struct.pack('<h',int(19000*max(-1,min(v,1))))
 with wave.open(str(folder/(name+'.wav')),'wb') as f:
  f.setparams((1,2,rate,0,'NONE','NONE'));f.writeframes(buf)
for i in range(8):make('gear'+str(i),[.24,.19,.138,.37,.45,.26,.49,.33][i],[680,490,870,321,1350,298,413,214][i],65+i*8,.76 if i in [3,7] else .49,cut=.21+i*.024)
for i in range(6):make('kind'+str(i),.18+i*.033,410+i*85,610+i*136,.12,tone=540+67*i)
for key,args in dict(step=(.24,121,63,.91,.018,2,0,.24),ice=(.18,519,145,.76),slide=(.46,250,120,.99,.04,1),jump=(.3,154,492,.68),land=(.27,139,34,.85),hit=(.18,720,209,.41),glass=(.235,1740,1020,.36),snow=(.23,200,40,.81),fill=(.59,212,793,.77,.13,1.3),cold=(.58,1432,440,.17,.04,2,777),lemon=(.54,637,107,.11,.015,2,325),click=(.102,820,1240,.11),start=(.91,393,785,.07,.07,1.4,588),end=(1.61,733,196,.1,.06,1.56,293),wind=(9,0,0,1,.1,1,0,.026)).items():make(key,*args)
make('confirm',.115,920,1540,.075,.002,2.4,1240)