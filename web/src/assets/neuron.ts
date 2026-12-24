// SPDX-License-Identifier: GPL-3.0-or-later
import {type Pen,type Point,point,random,side,unit,dot,glow,trace} from './light'

function bolt([x,y]:Point,end:Point,w:number){
 const dx=end[0]-x,dy=end[1]-y,len=Math.hypot(dx,dy)||1
 const steps=Math.max(4,Math.ceil(len/6.5)),p:Point[]=[[x,y]]
 for(let i=1;i<steps;i++){
  const f=(i+random(-.31,.31))/steps,s=random(.28,1)*(i%2?-1:1)*w/len
  p.push([x+dx*f-dy*s,y+dy*f+dx*s])
 }
 return [...p,end]
}
function arc(a:Point,b:Point,delay:number,w:number,span:number){
 const p=bolt(a,b,w*1.75),q=bolt(a,b,w*1.36)
 return (c:Pen,t:number)=>{
  const u=(t-delay)/span
  if(u<0||u>1)return
  const opacity=unit((1-u)*1.55)*(.87+.13*Math.cos(17*u))
  const path=trace(u<.39?p:q,u*3.85)
  glow(c,path,w,opacity)
  dot(c,path[path.length-1],w*1.1,opacity)
  dot(c,a,w*.75,opacity)
 }
}
export function impulse(){
 const s=side(),a:Point=[128+s*random(20,33),random(86,156)]
 const b:Point=[128-s*random(20,33),random(87,157)],m:Point=[random(117,139),random(92,153)]
 const d=random(.18,.3),arcs=[arc(a,m,0,3.4,d),arc(m,b,.11,3.5,d)]
 for(let i=0;i<4;i++)arcs.push(arc(i%2?m:b,point(),.135+i*.058,random(1.5,2.8),random(.13,.26)))
 return (c:Pen,t:number)=>{
  for(const draw of arcs)draw(c,t)
  return t<.6
 }
}
