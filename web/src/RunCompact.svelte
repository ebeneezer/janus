<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
 import type {Config} from './hostEdit'
 import {request} from './api'
 import Results from './Results.svelte'
 import {tree} from './servers.svelte'
 let {current}:{current:Config}=$props()
 let busy=$state(false),error=$state(''),queued=$state(false)
 let result=$state<import('./Results.svelte').Report>()
 async function run(start:boolean){
  if(busy)return
  const host=tree.configure
  if(start&&!confirm('Compact all eligible repositories on '+host+' now? Borg 2 archive deletions become permanent.'))return
  const url='client/hosts/'+encodeURIComponent(host)+'/maintenance'
  busy=true
  error=''
  try{
   if(start){
    await request(url,'POST',{revision:current.revision,confirm:true})
    queued=true
   }
   result=await request(url)
   queued=false
  }catch{error='Check the saved revision, repository IDs, permissions and state database. Another job may be active.'}
  finally{busy=false}
 }
</script>
<div class="line">
 <button type="button" disabled={busy||!tree.live[tree.configure]||result?.running} onclick={()=>run(true)}>Compact now</button>
 <button type="button" disabled={busy} onclick={()=>run(false)}>Refresh results</button>
</div>
{#if queued}<small>Compaction queued.</small>{/if}
{#if error}<small role="alert">{error}</small>{/if}
{#if result}<Results {result}/>{/if}
