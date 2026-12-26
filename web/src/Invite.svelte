<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
 import {request} from './api'
 import InviteQr from './InviteQr.svelte'
 let {server,disabled}:{server:string,disabled:boolean}=$props()
 const lifetime=600
 let key=$state(''),error=$state(''),busy=$state(false)
 let expires=0,remaining=$state(0)
 $effect(()=>{
  if(!key)return
  let timer:ReturnType<typeof setTimeout>
  function tick(){
   clearTimeout(timer)
   const ms=Math.min(lifetime*1000,expires-Date.now())
   if(ms<=0){key='';return}
   remaining=Math.ceil(ms/1000)
   timer=setTimeout(tick,ms%1000||1000)
  }
  tick()
  document.addEventListener('visibilitychange',tick)
  return ()=>{
   clearTimeout(timer)
   document.removeEventListener('visibilitychange',tick)
  }
 })
 async function issue(){
  const host=server
  error=''
  busy=true
  const start=Date.now()
  try{
   const ticket=await request<string>('client/invite','POST',host)
   if(host===server){
    expires=start+lifetime*1000
    key=ticket
   }
  }catch{error='Could not create an invitation.'}
  finally{busy=false}
 }
</script>
<div class="pad invite">
 <h3>Janus Hive</h3>
 {#if key}
  <section aria-label="Janus Hive invitation">
   <InviteQr ticket={key} {remaining} fraction={remaining/lifetime}/>
   <button type="button" onclick={()=>key=''}>Close</button>
  </section>
 {:else}
  <button type="button" onclick={issue} disabled={busy||disabled}>Create invitation QR code</button>
  <small>A new code replaces any unused invitation from this server.</small>
 {/if}
 {#if error}<small role="alert">{error}</small>{/if}
</div>
<style>
 .invite,section{display:grid;grid-template-columns:minmax(0,1fr);gap:8px;min-width:0}
 section{overflow:visible;border-color:transparent;box-shadow:none}
 .invite{border-bottom:1px solid var(--line)}
</style>
