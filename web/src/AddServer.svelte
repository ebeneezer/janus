<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
 import {embedded,ready} from './mobilePort'
 import {local} from './transport'
 import {tree} from './servers.svelte'
 import QrInput from './QrInput.svelte'
 import {added,notice,listed} from './added.svelte'

 let mode=$state(''),error=$state('')
 const errors:Record<number,string>={
  409:'This server is already in the Hive or conflicts with an existing server.',
  422:'Invalid invitation. Choose a new server QR code.',
  429:'The Hive is busy. Try again shortly.',
  503:'Could not add the server. Check both servers and use a fresh QR code.'
 }
 async function add(code:string){
  mode='add'
  try{
   const reply=await local(ready,'/api/client/servers',{
    method:'POST',body:JSON.stringify(code),signal:AbortSignal.timeout(29000)
   })
   const {status}=reply
   if(status===200)added(await reply.json())
   else error=errors[status]??'Could not add the server. Check the QR code.'
  }catch{error='No confirmation received. Check the server list before trying again.'}
  finally{mode=''}
 }
</script>

{#if embedded&&tree.all.length}
 <div role="group" class="stack" aria-label="Add server by QR">
  <h3>Add server by QR</h3>
  {#if !notice.name||listed()}<QrInput bind:mode bind:error reset={()=>notice.name=''} submit={add}/>{/if}
  {#if mode==='add'}<small role="status">Adding server…</small>{/if}
  {#if notice.name}<small role="status">QR code accepted. {notice.name} {listed()?'is in Servers.':'will appear in Servers. No need to scan again.'}</small>{/if}
  {#if error}<small role="alert">{error}</small>{/if}
 </div>
{/if}

<style>
 .stack{gap:9px}
 small{text-align:left}
</style>
