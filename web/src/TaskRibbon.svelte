<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
 import type {Header} from './tasks'
 import {scrolling,type Run} from './runs.svelte'
 import {caption} from './taskStats'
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
</script>
<div class={['ribbon',{moving}]} title={text}>
 {#if active}
  <div bind:contentRect={space}>
   <div class="belt" {@attach moving ? glide : undefined}>
    <span bind:contentRect={line}>{text}</span>
    {#if moving}
     <div aria-hidden="true">{#each Array(copies) as _}<span>{text}</span>{/each}</div>
    {/if}
   </div>
  </div>
 {:else if r?.files!=null}
  <div class="totals">{#each parts as part}<span>{part}</span>{/each}</div>
 {:else}<span>{text}</span>
 {/if}
</div>
<style>
 .ribbon{overflow:hidden;padding:2px 13px 10px;clear:both;font-size:12px;color:var(--muted);
  font-variant-numeric:tabular-nums;white-space:pre-wrap}
 [aria-hidden]{display:none}
 @media(prefers-reduced-motion:no-preference){
  .moving{mask-image:linear-gradient(90deg,transparent,#000 13px,#000 calc(100% - 13px),transparent)}
  .belt{position:relative;display:flex;width:max-content}
  [aria-hidden]{display:flex;position:absolute;left:100%}
  .belt span{white-space:pre;flex:none}
  .moving span{margin-inline-end:37px}
  .totals{animation:reveal var(--transition-time) ease}
 }
 @keyframes reveal{from{opacity:.25}to{opacity:1}}
</style>
