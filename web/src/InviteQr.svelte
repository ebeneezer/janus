<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
 import InviteSymbol from "./InviteSymbol.svelte"
 let {ticket,remaining,fraction}:{ticket:string,remaining:number,fraction:number}=$props()
 let status=$state("")
 const pad=(n:number)=>String(n).padStart(2,"0")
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
<InviteSymbol {ticket} {fraction}/>
<div class="instructions">
 <strong>Single use · <span role="timer">{pad(Math.floor(remaining/60))}:{pad(remaining%60)} left</span></strong>
 <span>In Janus on Android, tap <strong>Scan QR code and join</strong>. Include the whole code and its white border.</span>
 <small>Membership grants full Hive access.</small>
 <button type="button" onclick={copy}>Copy for desktop</button>
 {#if status}<small role="status">{status}</small>{/if}
</div>
<style>
 [role=timer]{font-variant-numeric:tabular-nums}
 .instructions{display:grid;gap:8px}
</style>
