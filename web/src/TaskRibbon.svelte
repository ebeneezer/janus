<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
 import type {Header} from './tasks'
 import type {Run} from './runs.svelte'
 import {caption} from './taskStats'
 import {glide} from './glide'
 let {row,r}:{row:Header,r?:Run}=$props()
 let text=$derived(caption(row,r))
 let active=$derived(r?.state==='running'&&!r.waiting_for_repo&&!row.disabled)
 let space=$state<DOMRectReadOnly>()
 let line=$state<DOMRectReadOnly>()
 // Measure one copy without the loop gap or the ribbon padding.
 let moving=$derived(active&&!!space?.width&&(line?.width??0)>space.width)
</script>
<div class={['ribbon',{moving}]} title={text}>
 {#if active}
  <div bind:contentRect={space}>
   <div class="belt" {@attach moving ? glide : undefined}>
    <span bind:contentRect={line}>{text}</span>
    {#if moving}<span aria-hidden="true">{text}</span>{/if}
   </div>
  </div>
 {:else}
  <span>{text}</span>
 {/if}
</div>
<style>
 .ribbon{overflow:hidden;padding:2px 13px 10px;clear:both;font-size:12px;color:var(--muted);
  font-variant-numeric:tabular-nums;white-space:pre-wrap}
 [aria-hidden]{display:none}
 @media(prefers-reduced-motion:no-preference){
  .moving{mask-image:linear-gradient(90deg,transparent,#000 13px,#000 calc(100% - 13px),transparent)}
  .belt{display:flex;width:max-content}
  .belt span{display:block;white-space:pre;flex:none}
  .moving span{margin-inline-end:37px}
  .ribbon>span{display:block;animation:reveal var(--transition-time) ease}
 }
 @keyframes reveal{from{opacity:.25}to{opacity:1}}
</style>
