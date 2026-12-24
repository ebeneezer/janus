// SPDX-License-Identifier: GPL-3.0-or-later
import {circuit} from './circuit'
import {impulse} from './neuron'
import {type Pen,random} from './light'

// Keep the flashes entirely inside the central arch of the 256 px app icon.
export function neurons(){
 let next=0,wire=-1
 let events:{start:number,paint:ReturnType<typeof circuit>}[]=[]
 return (c:Pen,t:number)=>{
  while(wire<=t){
   events.push({start:wire,paint:circuit()})
   wire+=random(.27,.58)
  }
  if(next<=t){
   events.push({start:t,paint:impulse()})
   next=t+random(.48,1.31)
  }
  c.save()
  c.lineCap=c.lineJoin='round'
  c.beginPath()
  c.moveTo(91,161)
  c.lineTo(91,103)
  c.quadraticCurveTo(92,84,123,70)
  c.lineTo(133,70)
  c.quadraticCurveTo(164,84,165,103)
  c.lineTo(165,161)
  c.lineTo(141,177)
  c.lineTo(115,177)
  c.closePath()
  c.clip()
  c.globalCompositeOperation='lighter'
  events=events.filter(e=>e.paint(c,t-e.start))
  c.restore()
 }
}
