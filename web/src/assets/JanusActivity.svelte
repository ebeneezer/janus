<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
 import {onMount} from 'svelte'
 import {neurons} from './neurons'
 let canvas:HTMLCanvasElement
 onMount(()=>{
  const c=canvas.getContext('2d')
  if(!c)return
  c.scale(canvas.width/256,canvas.height/256)
  c.imageSmoothingQuality="high"
  const icon=new Image()
  const motion=matchMedia('(prefers-reduced-motion: reduce)')
  const draw=neurons()
  let frame=0,previous=0,t=0
  function tick(ms:number){
   if(!c)return
   if(ms-previous>=40){
    t+=Math.min(.08,(ms-previous)/1000)
    previous=ms
    c.clearRect(0,0,256,256)
    c.drawImage(icon,0,0,256,256)
    draw(c,t)
   }
   frame=requestAnimationFrame(tick)
  }
  function reset(){
   cancelAnimationFrame(frame)
   if(!c||!icon.naturalWidth)return
   c.clearRect(0,0,256,256)
   c.drawImage(icon,0,0,256,256)
   if(!motion.matches)frame=requestAnimationFrame(tick)
  }
  icon.onload=reset
  icon.src='/assets/janus-app-icon-256.png'
  motion.addEventListener('change',reset)
  return ()=>{
   icon.onload=null
   motion.removeEventListener('change',reset)
   cancelAnimationFrame(frame)
  }
 })
</script>
<span role="img" aria-label="Tasks running"><canvas bind:this={canvas} width="112" height="112" aria-hidden="true"></canvas></span>
<style>
 span,canvas{display:block;width:100%;height:100%}
</style>
