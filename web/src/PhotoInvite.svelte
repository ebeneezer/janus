<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
 import {Camera,Server} from '@lucide/svelte'
 import {request} from './api'
 import {photograph} from './iosPhoto'
 type Ticket={key:string,server:string,address:string}
 let {mobile,busy=$bindable(),key=$bindable(),error=$bindable()}:{mobile:"ios"|"android",busy:boolean,key:string,error:string}=$props()
 let ticket=$state<Ticket>()
 async function capture(){
  if(busy)return
  busy=true
  key=error=''
  ticket=undefined
  try{
   const result=mobile==="ios"?await photograph():await request<Ticket|{error:string}|null>('android/invitation','POST',undefined,315000)
   if(!result)return
   if('error' in result){error=result.error;return}
   ticket=result
   key=ticket.key
  }catch{error='Could not read the QR code. Take another photo.'}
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
 <p>Open the camera and photograph the entire invitation QR code, including its white border.</p>
{/if}
<button type="button" class={{new:!key}} onclick={capture} disabled={busy}>
 <Camera size={19}/>{ticket?'Retake photo':'Photograph QR code'}
</button>
<small>Janus reads the code locally. The photo is discarded.</small>
<style>
 div{padding:12px;border-radius:10px;background:var(--pale);overflow-wrap:anywhere}
 strong{display:flex;align-items:center;gap:7px}
 div p{margin-top:6px}
 button{min-height:46px}
</style>
