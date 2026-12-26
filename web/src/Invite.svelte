<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
 import {request} from './api'
 import InviteQr from './InviteQr.svelte'
 let {server,disabled}:{server:string,disabled:boolean}=$props()
 let key=$state(''),error=$state(''),busy=$state(false)
 let dialog=$state<HTMLDialogElement>()
 $effect(()=>{
  if(!key||!dialog)return
  dialog.showModal()
  const timer=setTimeout(()=>dialog?.close(),600000)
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
<div class="pad stack">
 <h3>Janus Hive</h3>
 <button type="button" aria-haspopup="dialog" onclick={issue} disabled={busy||disabled}>Create invitation QR code</button>
 <small>A new code replaces any unused invitation from this server.</small>
 {#if error}<small role="alert">{error}</small>{/if}
</div>
{#if key}
 <dialog bind:this={dialog} aria-label="Janus Hive invitation" onclose={()=>key=''}>
  <InviteQr ticket={key}/>
 </dialog>
{/if}
<style>
 div{gap:8px;border-bottom:1px solid var(--line)}
 dialog{max-width:96vw;max-height:96dvh;padding:14px;color:var(--ink);background:var(--paper);
  border:1px solid var(--line);border-radius:13px}
 dialog::backdrop{background:#10181388}
 dialog[open]{display:grid;gap:14px;align-items:center;grid-template-columns:min(650px,96vw - 30px)}
 @media(min-aspect-ratio:6/5){
  dialog[open]{grid-template-columns:min(680px,57vw,96dvh - 30px) minmax(0,290px)}
 }
</style>
