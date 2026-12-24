<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script module lang="ts">
 type Entry={status:string,freed?:number|null}
 type Job={next?:number,report?:{time:number,error?:string,repositories?:Record<string,Entry>}}
 export type Report={running:boolean,compact?:Job,prune?:Job}
</script>
<script lang="ts">
 let {result}:{result:Report}=$props()
 const date=(s:number)=>new Date(s*1000).toLocaleString()
</script>
{#if result.running}<small>Maintenance in progress. Refresh for results.</small>{/if}
{#each [result.compact,result.prune] as job,i}
 <div>
  <b>{i===0?'Compaction':'Pruning'}</b>
  <small>{job?.next?'Next · '+date(job.next):'Schedule off'}</small>
  {#if job?.report}
   <small>Last run · {date(job.report.time)}</small>
   {#if job.report.error}<small role="alert">{job.report.error}</small>{/if}
   {#each Object.entries(job.report.repositories??{}) as [name,r]}
    <small>{name} · {r.status}{r.freed!=null?' · '+r.freed.toLocaleString()+' bytes freed':''}</small>
   {/each}
  {/if}
 </div>
{/each}
<style>small{display:block;overflow-wrap:anywhere}</style>
