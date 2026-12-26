<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
 import {Image,Server} from '@lucide/svelte'
 import {request} from './api'
 type Ticket={key:string,server:string,address:string}
 let {busy=$bindable(),key=$bindable(),error=$bindable()}:{busy:boolean,key:string,error:string}=$props()
 let ticket=$state<Ticket>()
 async function pick(){
  if(busy)return
  busy=true
  key=error=''
  ticket=undefined
  try{
   const result=await request<Ticket|{error:string}|null>('android/invitation','POST',undefined,315000)
   if(!result)return
   if('error' in result){error=result.error;return}
   ticket=result
   key=ticket.key
  }catch{error='Could not read the photo. Choose it again.'}
  finally{busy=false}
 }
</script>
{#if ticket && key===ticket.key}
 <div role="status">
  <strong><Server size={18}/>{ticket.server}</strong>
  <small>{ticket.address}</small>
  <p>Confirm that this is the server you trust.</p>
 </div>
{:else}
 <p>Photograph the invitation QR code on the other screen. Choose the photo within ten minutes.</p>
{/if}
<button type="button" class={{new:!key}} onclick={pick} disabled={busy}>
 <Image size={19}/>{ticket?'Choose another photo':'Choose QR photo'}
</button>
<small>Janus reads the photo on this device.</small>
<style>
 div{padding:12px;border-radius:10px;background:var(--pale);overflow-wrap:anywhere}
 strong{display:flex;align-items:center;gap:7px}
 div p{margin-top:6px}
 button{min-height:46px}
</style>
