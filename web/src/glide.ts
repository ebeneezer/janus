// SPDX-License-Identifier: GPL-3.0-or-later
import {transitionMs} from './motion'
// Change velocity without resetting the current position, even on a quick reversal.
export function glide(belt:HTMLElement){
 const card=belt.closest('article')!
 const motion=matchMedia('(prefers-reduced-motion: no-preference)')
 const stop=new AbortController()
 const {signal}=stop
 let animation:Animation|undefined,frame=0,speed=0
 function ease(){
  cancelAnimationFrame(frame)
  const player=animation
  if(!player)return
  const from=speed,to=card.matches(':hover,:focus-within')?0:1
  const started=performance.now()
  function step(now:number){
   const t=Math.min(1,Math.max(0,(now-started)/transitionMs))
   speed=from+(to-from)*t*t*(3-2*t)
   player!.playbackRate=speed
   if(t<1)frame=requestAnimationFrame(step)
  }
  frame=requestAnimationFrame(step)
 }
 function start(){
  animation?.cancel()
  cancelAnimationFrame(frame)
  animation=undefined
  if(!motion.matches)return
  animation=belt.animate([{transform:'translateX(0)'},{transform:'translateX(-50%)'}],
   {duration:Math.max(22000,belt.offsetWidth*25),iterations:Infinity})
  animation.playbackRate=speed=0
  ease()
 }
 for(const event of ['pointerenter','pointerleave','focusin','focusout'])
  card.addEventListener(event,()=>queueMicrotask(()=>{if(!signal.aborted)ease()}),{signal})
 motion.addEventListener('change',start,{signal})
 start()
 return ()=>{stop.abort();cancelAnimationFrame(frame);animation?.cancel()}
}
