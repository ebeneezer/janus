<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
 import type {Run} from './runs.svelte'
 import {percent} from './taskStats'
 import {amount} from './amounts'
 import './progress.css'
 import TaskRates from './TaskRates.svelte'
 import TaskFiles from './TaskFiles.svelte'
 let {r}:{r:Run}=$props()
 let active=$derived(r.state==='running')
 let pct=$derived(percent(r))
 let samples=$derived(r.chart??[])
 let peak=$derived(Math.max(1,...samples))
 let line=$derived(samples.length===1?[samples[0],samples[0]]:samples)
 let points=$derived(line.map((x,i)=>
  [i*140/(line.length-1),31-28*x/peak].join(',')).join(' '))
</script>
{#if r.error}<small class="run-error" role="alert">{r.error}</small>{/if}
{#if !r.waiting_for_repo&&(active||r.elapsed&&(r.total||r.files||r.bytes||r.state==='complete'))}
 <div class="performance">
  <div>
   <div class="volume"><strong>{pct===null?(active?'Preparing…':'—'):pct+'%'}</strong>
    <span>{r.files||0} {r.files===1?'file':'files'}</span>
   </div>
   <progress max="100" value={pct??undefined} aria-label="Transfer progress"></progress>
   <small>{amount(r.bytes)}{#if r.total&&r.bytes!==r.total} / {amount(r.total)}{/if}</small>
  </div>
  <svg viewBox="0 0 140 34" preserveAspectRatio="none" role="img" aria-label="Transfer rate history">
   {#if points}
   <polygon points={'0,33 '+points+' 140,33'}/>
   <polyline {points} vector-effect="non-scaling-stroke"/>
   {/if}
  </svg>
  <TaskRates {r}/>
  {#if active&&r.recent?.length}<TaskFiles names={r.recent}/>{/if}
 </div>
{/if}
