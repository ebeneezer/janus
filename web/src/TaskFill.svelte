<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
 let {pct,running}:{pct:number|null,running:boolean}=$props()
</script>
{#if pct!==null}
 <div class={['fill',{running}]} style:width={pct+'%'} aria-hidden="true"></div>
{/if}
<style>
 .fill{position:absolute;inset:0 auto 0 0;z-index:-1;overflow:hidden;pointer-events:none;
  background:color-mix(in srgb,var(--accent) 10%,transparent)}
 .running{background:color-mix(in srgb,var(--accent) 19%,transparent)}
 @media(prefers-reduced-motion:no-preference){
  .fill{transition:width var(--transition-time) linear}
  .running::after{content:"";position:absolute;inset:0;
   background:linear-gradient(105deg,transparent 14%,color-mix(in srgb,var(--accent) 32%,transparent) 62%,transparent 78%);
   animation:wave 2.9s ease-in-out infinite}
 }
 @keyframes wave{from{transform:translateX(-100%)}to{transform:translateX(100%)}}
</style>
