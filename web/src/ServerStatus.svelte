<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
 import CheckNow from './CheckNow.svelte'
 import {editing} from './editing.svelte'
 import {progress} from './indexing.svelte'
 import {subscribe,type Status} from './samples'
 import {ui} from './state.svelte'
 import {tree} from './servers.svelte'
 let {count}:{count:number}=$props()
 let data=$state<Status|null>(null)
 let focus=$derived(editing.current?.server||ui.active||tree.opened)
 let now=$state(performance.now())
 $effect(()=>{
  const server=focus
  void tree.saved
  data=null
  progress.server=server
  progress.info=undefined
  if(!server||!tree.remote||!tree.live[server])return
  const stop=subscribe(server,d=>{now=performance.now();data=d})
  const tick=setInterval(()=>{now=performance.now()},200)
  return ()=>{stop();clearInterval(tick)}
 })
</script>
{#if focus&&tree.remote}
 <div class="metric servermetric">
  <b>{focus}<span>{count}</span></b>
  <div><small>janusd</small>{data?.version??'—'}</div>
  <div title="CPU utilization on the server host"><small>CPU</small>{data?.cpu_percent==null?'—':data.cpu_percent.toFixed(1)+'%'}</div>
  <div title="TCP connection time from the client to the janusd port"><small>Ping</small>{data?.ping_ms==null?'—':data.ping_ms.toFixed(2)+' ms'}</div>
  {#if data?.indexer}
   <div class="countdown" title={'Next check · interval '+data.indexer.interval_seconds+' s · Edit host to change'}>
    <small>Indexer</small>{!data.indexer.enabled?'Off':data.deadline==null?'—':Math.max(0,Math.ceil((data.deadline-now)/1000))+' s'}
   </div>
  {/if}
  {#key focus}<CheckNow server={focus} info={data?.indexer}/>{/key}
 </div>
{/if}
<style>.countdown{min-width:5ch}</style>
