let [rows,indices,ball,pivots]=require("./fit_grip.json");
const mul=(v,k)=>[v[0]*k,v[1]*k,v[2]*k],add=(a,b)=>[a[0]+b[0],a[1]+b[1],a[2]+b[2]],sub=(a,b)=>[a[0]-b[0],a[1]-b[1],a[2]-b[2]],dot=(a,b)=>a[0]*b[0]+a[1]*b[1]+a[2]*b[2],len=v=>Math.sqrt(dot(v,v)),cross=([x,y,z],[a,b,c])=>[y*c-z*b,z*a-x*c,x*b-y*a],unit=v=>mul(v,1/(len(v)||1)),rot=(v,i,a)=>{let b=v.slice(),j=(i+1)%3,k=(i+2)%3;b[j]=v[j]*Math.cos(a)-v[k]*Math.sin(a);b[k]=v[k]*Math.cos(a)+v[j]*Math.sin(a);return b},near=(a,b)=>{let v=sub(b,a);return add(a,mul(v,Math.max(0,Math.min(1,-dot(v,a)/(dot(v,v)||1)))))}
let faces=[]
for(let i=0;i<indices.length;i+=3){let f=indices.slice(i,i+3);faces.push([...f,Math.max(...f.map(j=>rows[j][1]))])}
ball=[...new Map(ball.map(v=>[v.join(),mul(v,810)])).values()]
pivots=pivots.map(v=>mul(v,1000))
function fit([x,y,z,hand,curl,bend,stretch,thumb,tip,tlen,tilt,twist=0,fing=1,thin=1,pad=1],amount=1,info=false){
 let center=add([x,y,z],pivots[1])
 let pts=rows.map(([v,g,...weights])=>{
  let p=[0,0,0]
  for(let [b,w] of weights){
    let u=mul(v,1000)
    while(b){
     let a=sub(u,pivots[b])
     if(b==1)a[0]*=1+(hand-1)*amount
     if(b==2){a[0]*=1+(thin-1)*amount;a[2]*=1+(stretch-1)*amount;a=rot(a,1,curl*amount)}
     if(b==3){a[0]*=pad;a[2]*=1+(fing-1)*amount;a=rot(a,1,bend*amount)}
     if(b==4){a[1]*=1+(tlen-1)*amount;a=rot(rot(rot(a,0,.1*amount),2,thumb*amount),0,tilt*amount)}
     if(b==5)a=rot(a,2,tip*amount)
     u=add(pivots[b],a)
     b=[-1,0,1,2,1,4][b]
    }
    p=add(p,mul(u,w))
  }
  return sub(p,center)
 })
 let gaps=[999,999,999,999,999,999],points=[]
 for(let [i,j,k,g] of faces){
  let a=pts[i],b=pts[j],c=pts[k]
  let n=unit(cross(sub(b,a),sub(c,a))),q=mul(n,dot(n,a))
  if(dot(cross(a,b),n)<0||dot(cross(b,c),n)<0||dot(cross(c,a),n)<0){
    q=near(a,b);for(let r of [near(b,c),near(c,a)])if(dot(r,r)<dot(q,q))q=r
  }
  let d=len(q)
  if(d>94+gaps[g])continue
  let norm=rot(unit(q),1,-twist)
  let bound=-999
  for(let v of ball)bound=Math.max(bound,dot(v,norm))
  if(d-bound<gaps[g]){gaps[g]=d-bound;points[g]=q}
 }
 if(info)console.log(gaps.map(x=>+x.toFixed(2)),points.map(v=>v.map(Math.round)),[3,5].map(b=>pts.filter((p,i)=>rows[i][1]==b).sort((a,b)=>a[0]-b[0])[0].map(Math.round)))
 return gaps
}
const ref=[-160,6.65,-77,.93,.61788,.68,1.57228,.94465,.62362,1.48373,.10935,-.84035,1.36283,.83021];
let a=[-152,-17,-104,.94,.303,.824,1.58,1.16,.54,1.51,-.14,-.84035,1.44,.83];let poses=[a,
[-142,-22,-106,.90,.30,1.15,1.67,1.25,.62,1.61,-.19,-.84035,2.1,.84,.64],
[-142,-23,-106,.9,.29,1.18,1.7,1.28,.6,1.63,-.23,-.84035,2.22,.84,.66],
[-142,-22,-107,.9,.31,1.23,1.69,1.27,.64,1.64,-.25,-.84035,2.23,.84,.6],
[-142,-24,-108,.9,.38,1.23,1.74,1.29,.58,1.65,-.3,-.84035,2.24,.84,.59],
[-142,-25,-110,.9,.4,1.2,1.75,1.29,.59,1.64,-.33,-.84035,2.06,.84,.62]]
for(let [n,p] of poses.entries()){fit(p,1,true);require("fs").writeFileSync("Tools/out/param"+n+".json",JSON.stringify(p))}