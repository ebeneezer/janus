<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
 import {onMount} from 'svelte'
 import {scan} from './scan'
 let {label,finish}:{label:string,finish:(code?:string,message?:string)=>void}=$props()
 let dialog:HTMLDialogElement,video:HTMLVideoElement
 let hint=$state('Fit one QR code and its white border in the square.')
 const controller=new AbortController()
 function cancel(){
  if(!controller.signal.aborted){controller.abort();finish()}
 }
 onMount(()=>{
  dialog.showModal()
  const {signal}=controller
  document.addEventListener('visibilitychange',()=>{if(document.hidden)cancel()},{signal})
  window.addEventListener('pagehide',cancel,{signal})
  const timer=setTimeout(()=>hint='Move closer, avoid reflections and keep the whole code in view.',8000)
  scan(video,signal).then(code=>{
   if(!signal.aborted)finish(code)
  }).catch(e=>{
   if(!signal.aborted)finish('',e?.name==='NotAllowedError'?
    'Allow camera access for Janus in Android settings.':'Camera unavailable. Try scanning again.')
  })
  return ()=>{controller.abort();clearTimeout(timer);dialog.close()}
 })
</script>
<dialog bind:this={dialog} aria-label={label} oncancel={cancel}>
 <video bind:this={video} autoplay muted playsinline aria-label="Live camera"></video>
 <small role="status">{hint}</small>
 <button type="button" onclick={cancel}>Cancel</button>
</dialog>
<style>
 dialog{width:min(94vw,70dvh,540px);padding:12px;color:var(--ink);background:var(--paper);
  border:0;border-radius:14px}
 dialog::backdrop{background:#071210d9}
 video{display:block;width:100%;aspect-ratio:1;object-fit:cover;background:black;
  border:3px solid var(--accent);border-radius:8px}
 small{margin:10px auto;text-align:center}
 button{min-height:44px;width:100%}
</style>
