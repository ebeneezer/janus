<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
 import {request} from './api'
 import InviteQr from './InviteQr.svelte'
 let {server,disabled}:{server:string,disabled:boolean}=$props()
 let key=$state(''),error=$state(''),busy=$state(false)
 $effect(()=>{
  if(!key)return
  const timer=setTimeout(()=>key='',600000)
  return ()=>clearTimeout(timer)
 })
 async function issue(){
  const host=server
  error=''
  busy=true
  try{
   const ticket=await request<string>('client/invite','POST',host)
   if(host===server)key=ticket
  }catch{error='Could not create an invitation.'}
  finally{busy=false}
 }
</script>
<div class="pad invite">
 <h3>Janus Hive</h3>
 {#if key}
  <section aria-label="Janus Hive invitation">
   <InviteQr ticket={key}/>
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
 .invite{border-bottom:1px solid var(--line)}
</style>
