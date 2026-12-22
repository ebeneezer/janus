<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
 import {untrack} from 'svelte'
 import {Check} from '@lucide/svelte'
 import {settings,network,type Config} from './hostEdit'
 import {tree} from './servers.svelte'
 import HostFields from './HostFields.svelte'
 import PeerFields from './PeerFields.svelte'
 let {current,busy=$bindable()}:{current:Config,busy:boolean}=$props()
 let host=$state(untrack(()=>structuredClone($state.snapshot(current.host))))
 let change=$derived(network(host)!==network(current.host))
 let acknowledged=$state(false),error=$state('')
 async function save(e:SubmitEvent){
  e.preventDefault()
  if(busy||change&&!acknowledged)return
  error=''
  busy=true
  try{
   const result=await settings(tree.configure,{host,revision:current.revision})
   const row=tree.all.find(x=>x.name===tree.configure)
   if(row&&result.host.borg_version)row.borg_version=result.host.borg_version
   tree.saved++
   tree.configure=''
  }catch(e){error=(e as Error).message}
  finally{busy=false}
 }
</script>
<form onsubmit={save}>
 <fieldset class="pad" disabled={busy}>
  <HostFields {host}/>
  {#if host.backup?.prune_days&&host.backup.prune_days!==current.host.backup?.prune_days}
   <small>Saving enables scheduled archive deletion on every repository.</small>
  {/if}
  <PeerFields {host}/>
  {#if change}
   <label><input type="checkbox" required bind:checked={acknowledged}/> Apply network changes
    <small>Names and addresses must match peer configuration and certificates. Changes can disconnect clients or hide existing tasks.</small>
   </label>
  {/if}
  {#if error}<small role="alert">{error}</small>{/if}
  <button class="primary" disabled={change&&!acknowledged}><Check size={16}/>{busy?'Saving…':'Save host'}</button>
 </fieldset>
</form>
<style>
 fieldset{display:grid;grid-template-columns:minmax(0,1fr);gap:14px}
 input{width:auto;accent-color:var(--accent)}
 [role=alert]{overflow-wrap:anywhere;padding:9px}
</style>
