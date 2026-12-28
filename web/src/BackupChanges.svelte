<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
 import type {Run} from './runs.svelte'
 let {changes,bytes}:{changes:NonNullable<Run['changes']>,bytes?:number}=$props()
 const labels={
  block:'Skipped block device',char:'Skipped character device',
  attributes:'Some ACLs or extended attributes were not saved',
  hardlink:'Hard link saved as a separate file',
  existing:'Existing directory · Local settings retained',
  xattrs:'Some ACLs or extended attributes were not restored',
  owner:'Owner or group not restored',mode:'Permissions restricted',time:'Modification time not restored',
  added:'Added · Included',
  removed:'Removed · Not backed up',
  modified:'Modified',
  unstable:'Changed while reading · The saved copy may be inconsistent'
 }
 const size=(n:number)=>n.toLocaleString()+(n===1?' byte':' bytes')
 let omitted=$derived(changes.count-changes.items.length)
</script>
<div>
 {#if changes.restore||changes.devices}<strong>Restore omissions · {changes.count.toLocaleString()}</strong>{:else}
 <strong>Source changes · {changes.count.toLocaleString()}</strong>
 <small>Planned {size(changes.planned)}{#if bytes!=null}{' · Backed up '+size(bytes)}{/if}</small>
 {/if}
 {#each changes.items as {kind,path,before,after,major,minor}}
  <div class="change">
   <bdi>{path}</bdi>
   <small>{labels[kind]}
    {#if major!=null&&minor!=null} · {major}:{minor} · Metadata retained in the archive{/if}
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
