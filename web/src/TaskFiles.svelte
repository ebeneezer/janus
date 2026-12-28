<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
 import {flip} from 'svelte/animate'
 import {prefersReducedMotion} from 'svelte/motion'
 let {names}:{names:[number,string][]}=$props()
</script>
<div class="recent" role="list" aria-label="Recent files (sampled)">
 {#each names as [id,name] (id)}
  <div role="listitem" title={name} animate:flip={{duration:prefersReducedMotion.current?0:200}}>
   <bdi>{name}</bdi>
  </div>
 {/each}
</div>
<style>
 .recent{grid-column:1/-1;min-width:0;height:80px;overflow:hidden;display:flex;flex-direction:column;
  justify-content:flex-end;color:var(--muted);font-size:12px;line-height:20px}
 [role=listitem]{flex:none;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
 [role=listitem]:last-child{color:var(--ink)}
 @media(prefers-reduced-motion:no-preference){
  bdi{display:block;overflow:hidden;text-overflow:ellipsis;animation:enter 200ms ease-out}
 }
 @keyframes enter{from{opacity:0;transform:translateY(12px)}}
</style>
