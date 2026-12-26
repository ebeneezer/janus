<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
 import {encode} from 'uqr'
 let {ticket}:{ticket:string}=$props()
 let status=$state('')
 let qr=$derived.by(()=>{
  try{
   const {size,data}=encode(ticket,{border:4,ecc:'M'})
   const path=data.map((row,y)=>row.map((v,x)=>v?`M${x} ${y}h1v1h-1z`:'').join('')).join('')
   return {size,path}
  }catch{return null}
 })
 async function copy(){
  try{
   if(navigator.clipboard)await navigator.clipboard.writeText(ticket)
   else{
    let done=false
    const send=(e:ClipboardEvent)=>{
     if(!e.clipboardData)return
     e.preventDefault()
     e.clipboardData.setData('text/plain',ticket)
     done=true
    }
    document.addEventListener('copy',send)
    try{document.execCommand('copy')}
    finally{document.removeEventListener('copy',send)}
    if(!done)throw Error()
   }
   status='Copied'
  }catch{status='Clipboard unavailable'}
 }
</script>
{#if qr}
 <svg xmlns="http://www.w3.org/2000/svg" viewBox={`0 0 ${qr.size} ${qr.size}`}
  role="img" aria-label="Invitation QR code" shape-rendering="crispEdges">
  <rect width="100%" height="100%" fill="white"/>
  <path fill="black" d={qr.path}/>
 </svg>
{:else}
 <p role="alert">Could not create the QR code.</p>
{/if}
<div class="instructions">
 <strong>Single use · Valid for 10 minutes</strong>
 <span>In Janus on Android, tap <b>Photograph QR code</b>. Include the whole code and its white border.</span>
 <small>Membership grants full Hive access.</small>
 <button type="button" onclick={copy}>Copy for desktop</button>
 {#if status}<small role="status">{status}</small>{/if}
</div>
<style>
 svg{width:100%;max-width:320px;margin:auto;display:block;forced-color-adjust:none}
 .instructions{display:grid;gap:8px}
</style>
