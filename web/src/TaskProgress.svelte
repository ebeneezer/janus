<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
 import type {Run} from './runs.svelte'
 import './progress.css'
 let {r}:{r:Run}=$props()
 let active=$derived(r.state==='running')
 let pct=$derived(r.state==='complete'||r.state==='waiting'?100:r.total?Math.min(99,Math.floor(100*(r.bytes||0)/r.total)):null)
 const mb=(n=0)=>(n/1000000).toLocaleString(undefined,{maximumFractionDigits:2})+' MB'
 let samples=$derived(r.chart?.length?r.chart:r.rate?[r.rate]:[])
 let peak=$derived(Math.max(1,...samples))
 let points=$derived([0,...samples].map((x,i)=>
  [i*140/Math.max(1,samples.length),31-28*x/peak].join(',')).join(' '))
</script>
{#if r.error}<small class="run-error" role="alert">{r.error}</small>{/if}
{#if active||r.elapsed&&r.total}
 <div class="performance">
  <div>
   <div class="line"><strong>{pct===null?(active?'Preparing…':'—'):pct+'%'}</strong>
    <span class="spacer"></span>{r.files||0} {(r.files===1?'file':'files')}
   </div>
   <progress max="100" value={pct??undefined} aria-label="Restore progress"></progress>
   <small>{mb(r.bytes)}{#if r.total} / {mb(r.total)}{/if}</small>
  </div>
  <div>
   <svg viewBox="0 0 140 34" preserveAspectRatio="none" role="img" aria-label="Transfer rate history">
    <polygon points={'0,33 '+points+' 140,33'}/>
    <polyline {points} vector-effect="non-scaling-stroke"/>
   </svg>
   <small>{active?'Now':'Average'} · {mb(r.rate)}/s</small>
  </div>
 </div>
{/if}
