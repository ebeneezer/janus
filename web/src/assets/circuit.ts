// SPDX-License-Identifier: GPL-3.0-or-later
import {type Pen,type Point,random,side,unit,trace,dot,glow} from './light'

function wire(a:Point,b:Point):Point[]{
 const [x,y]=a,[u,v]=b,d=Math.min(Math.abs(u-x),Math.abs(v-y))
 const dx=u-x-Math.sign(u-x)*d,dy=v-y-Math.sign(v-y)*d,f=Math.random()
 return [a,[x+dx*f,y+dy*f],[u-dx*(1-f),v-dy*(1-f)],b]
}
export function circuit(){
 const path=wire([128+side()*random(27,35),random(90,154)],[random(112,146),random(87,161)])
 const taps=Array.from({length:2},()=>{
  const joint=trace(path,random(.22,.84)).at(-1)!
  return wire(joint,[joint[0]+random(-15,15),Math.max(80,Math.min(164,joint[1]+side()*random(8,24)))])
 })
 const life=random(1,2.55)
 return (c:Pen,t:number)=>{
  const f=t/life,z=unit(Math.min(f*3.4,(1-f)*3.6)),a=unit(z*2)*.77
  const part=trace(path,z)
  glow(c,part,1.45,.66*a)
  dot(c,part.at(-1)!,2.1,a)
  for(const branch of taps){
   const p=trace(branch,(z-.44)*1.8)
   glow(c,p,1.22,.68*a)
   if(p.length>1)dot(c,p.at(-1)!,1.55,.9*a)
  }
  return t<life
 }
}
