<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
 import type {Run} from './runs.svelte'
 let {changes,bytes}:{changes:NonNullable<Run['changes']>,bytes?:number}=$props()
 const labels={
  added:'Added · Included',
  removed:'Removed · Not backed up',
  modified:'Modified',
  unstable:'Changed while reading · The saved copy may be inconsistent'
 }
 const size=(n:number)=>n.toLocaleString()+(n===1?' byte':' bytes')
 let omitted=$derived(changes.count-changes.items.length)
</script>
<div>
 <strong>Source changes · {changes.count.toLocaleString()} {changes.count===1?'path':'paths'}</strong>
 <small>Planned {size(changes.planned)}{#if bytes!=null}{' · Backed up '+size(bytes)}{/if}</small>
 {#each changes.items as {kind,path,before,after}}
  <div class="change">
   <bdi>{path}</bdi>
   <small>{labels[kind]}
    {#if before!=null&&after!=null&&before!==after}
     · {size(before)} → {size(after)}
    {:else if after!=null}
     · {size(after)}
    {:else if before!=null}
     · {size(before)} at scan time
    {/if}
   </small>
  </div>
 {/each}
 {#if omitted>0}<small>{omitted.toLocaleString()} more not shown</small>{/if}
</div>
<style>
 .change{border-top:1px solid var(--line);margin:6px 0;padding-top:6px}
 bdi{white-space:pre-wrap;overflow-wrap:anywhere}
</style>
