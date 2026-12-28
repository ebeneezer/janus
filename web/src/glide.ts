// SPDX-License-Identifier: GPL-3.0-or-later
import {transitionMs} from './motion'
// Ease through hover and focus changes.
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
 // Keep the pixel offset when a live value changes the loop length.
 let period=1,scale=50
 const resize=new ResizeObserver(([entry])=>{
  const width=entry.contentRect.width
  if(!animation||!width||period===width*scale)return
  const offset=Number(animation.currentTime)%period
  period=width*scale
  animation.effect!.updateTiming({duration:period})
  animation.currentTime=offset%period
 })
 function start(){
  resize.disconnect()
  animation?.cancel()
  cancelAnimationFrame(frame)
  animation=undefined
  if(!motion.matches)return
  const width=belt.getBoundingClientRect().width||1
  scale=Math.max(50,22000/width)
  period=width*scale
  animation=belt.animate([{transform:'translateX(0)'},{transform:'translateX(-100%)'}],
   {duration:period,iterations:Infinity})
  animation.playbackRate=speed=0
  resize.observe(belt)
  ease()
 }
 for(const event of ['pointerenter','pointerleave','focusin','focusout'])
  card.addEventListener(event,()=>queueMicrotask(()=>{if(!signal.aborted)ease()}),{signal})
 motion.addEventListener('change',start,{signal})
 start()
 return ()=>{resize.disconnect();stop.abort();cancelAnimationFrame(frame);animation?.cancel()}
}
