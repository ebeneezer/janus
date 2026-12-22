<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
 import type {Header} from './tasks'
 import type {Run} from './runs.svelte'
 import {caption} from './taskStats'
 import {glide} from './glide'
 let {row,r}:{row:Header,r?:Run}=$props()
 let text=$derived(caption(row,r))
 let moving=$derived(r?.state==='running'&&!row.disabled)
</script>
<div class={['ribbon',{moving}]} title={text}>
 {#if moving}
  <div class="belt" {@attach glide}>
   <span>{text}</span><span aria-hidden="true">{text}</span>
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
  .moving{padding-inline:0;mask-image:linear-gradient(90deg,transparent,#000 13px,#000 calc(100% - 13px),transparent)}
  .belt{display:flex;min-width:200%;width:max-content}
  .belt span{display:block;white-space:pre;flex:1;padding:0 24px 0 13px}
  .ribbon>span{display:block;animation:reveal var(--transition-time) ease}
 }
 @keyframes reveal{from{opacity:.25}to{opacity:1}}
</style>
