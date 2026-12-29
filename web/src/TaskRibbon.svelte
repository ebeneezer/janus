<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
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
 {text}{#if ratio}  ·  <svg role="img" aria-label="Compression" width="14" height="14" viewBox="0 0 16 16"
  fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"
  style="vertical-align:-2px">
  <path d="M12 4V2H5a3 3 0 0 0-3 3v3a3 3 0 0 0 3 3h8M8 7h6m-3 0v7m-3 0h6"/>
 </svg> {ratio}{/if}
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
