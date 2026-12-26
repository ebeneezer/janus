<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
 import {Clock3} from '@lucide/svelte'
 import {tree} from './servers.svelte'
 let {name}:{name:string}=$props()
 let row=$derived(Object.hasOwn(tree.exclusions,name)?tree.exclusions[name]:undefined)
 let more=$derived(row?row.total-row.confirmed-row.pending.length:0)
</script>
{#if row}
 <div role="status">
  <i><Clock3 size={15}/></i>
  <div>Exclusion confirmed on {row.confirmed} of {row.total} servers
   <span>Pending · {row.pending.join(', ')}{more>0?' +'+more:''}</span>
  </div>
 </div>
{/if}
<style>
 [role=status]{display:flex;text-align:left;width:fit-content;max-width:100%;align-items:flex-start;gap:7px;padding:8px 9px;
  margin-top:5px;border-radius:7px;border-left:3px solid #e1aa24;
  background:color-mix(in srgb,#f5be29 16%,var(--paper));color:var(--ink);
  overflow-wrap:anywhere;font-size:12px;line-height:1.45}
 i{display:flex;padding-top:1px;color:color-mix(in srgb,#e1aa24 54%,var(--ink))}
 span{display:block;font-weight:600}
</style>
