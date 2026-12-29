<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
 import {ArrowsToAxisVertical} from '@lucide/svelte'
 import type {Header} from './tasks'
 import {scrolling,type Run} from './runs.svelte'
 import {caption} from './taskStats'
 import {decimal} from './amounts'
 import './tasks.css'
 import {glide} from './glide'
 let {row,r}:{row:Header,r?:Run}=$props()
 let parts=$derived(caption(row,r))
 let text=$derived(parts.join("  ·  "))
 let active=$derived(r?.state==='running'&&!r.waiting_for_repo&&!row.disabled)
 let space=$state<DOMRectReadOnly>()
 let line=$state<DOMRectReadOnly>()
 let key=$derived(row.server+':'+row.id)
 let moving=$derived(active&&scrolling.has(key))
 $effect(()=>{
  if(!active)scrolling.delete(key)
  else if(space?.width&&line&&line.width>space.width)scrolling.add(key)
 })
 let copies=$derived(line?.width?Math.ceil((space?.width??0)/line.width):0)
 let ratio=$derived(r?.compression==null?'':decimal.format(r.compression))
</script>
{#snippet metrics()}
 {text}{#if ratio}{"  ·  "}<ArrowsToAxisVertical size={14} role="img" aria-label="Compression" style="vertical-align:-2px"/> {ratio}{/if}
{/snippet}
<div class={['ribbon',{moving}]} title={ratio?text+"  ·  Compression "+ratio:text}>
 {#if active}
  <div bind:contentRect={space}>
   <div class="belt" {@attach moving ? glide : undefined}>
    <span bind:contentRect={line}>{@render metrics()}</span>
    {#if moving}
     <div aria-hidden="true">{#each Array(copies) as _}<span>{@render metrics()}</span>{/each}</div>
    {/if}
   </div>
  </div>
 {:else if r?.files!=null}
  <div class="totals">{#each parts as part}<span>{part}</span>{/each}</div>
 {:else}<span>{text}</span>
 {/if}
</div>
