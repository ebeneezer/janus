// SPDX-License-Identifier: GPL-3.0-or-later
export type Point=[number,number]
export type Pen=CanvasRenderingContext2D
export const random=(lo:number,hi:number)=>lo+(hi-lo)*Math.random()
export const side=()=>Math.random()<.5?-1:1
export const point=():Point=>[random(99,157),random(85,159)]
export const unit=(v:number)=>Math.max(0,Math.min(1,v))
export function trace(path:Point[],t:number){
 const f=unit(t)*(path.length-1),k=Math.floor(f),p=path.slice(0,k+1)
 if(k+1<path.length){
  const [x,y]=path[k],[a,b]=path[k+1]
  p.push([x+(a-x)*(f-k),y+(b-y)*(f-k)])
 }
 return p
}
export function dot(c:Pen,[x,y]:Point,r:number,a:number){
 const g=c.createRadialGradient(x,y,0,x,y,r*5)
 g.addColorStop(0,'#30ff64')
 g.addColorStop(.48,'#30ff6469')
 g.addColorStop(1,'#30ff6400')
 c.globalAlpha=unit(a*.8)
 c.fillStyle=g
 c.fillRect(x-5*r,y-5*r,10*r,10*r)
 c.globalAlpha=unit(a)
 c.fillStyle='#edfff8'
 c.beginPath()
 c.arc(x,y,r,0,Math.PI*2)
 c.fill()
}
export function glow(c:Pen,p:Point[],w:number,a:number){
 c.beginPath()
 c.moveTo(...p[0])
 for(let i=1;i<p.length;i++)c.lineTo(...p[i])
 function stroke(width:number,alpha:number,color:string){
  c.lineWidth=width*w
  c.globalAlpha=unit(a*alpha)
  c.strokeStyle=color
  c.stroke()
 }
 stroke(4.8,.12,'#00ff6a')
 stroke(2.6,.32,'#26ff50')
 stroke(1.35,.72,'#41ff60')
 stroke(.68,1,'#f6fff8')
}
