<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
 import {PanelTopOpen,PanelTopClose} from '@lucide/svelte'
 import type {Header} from './tasks'
 import {progress,status} from './runs.svelte'
 import {percent} from './taskStats'
 import TaskActions from './TaskActions.svelte'
 import TaskBody from './TaskBody.svelte'
 import TaskFill from './TaskFill.svelte'
 import TaskRibbon from './TaskRibbon.svelte'
 import TaskProgress from './TaskProgress.svelte'
 let {row}:{row:Header}=$props()
 let expanded=$state(false)
 let run=$derived(progress(row))
 let pct=$derived(percent(run))
 let label=$derived(expanded?'Minimize task':'Restore task')
</script>
<article class={['record',{inactive:row.disabled,expanded}]} aria-label={row.name||row.kind+' · '+row.server}>
 <TaskFill {pct} running={run?.state==='running'}/>
 <button class="icon fold toggle" title={label} aria-label={label} aria-expanded={expanded} onclick={()=>expanded=!expanded}>
  {#if expanded}<PanelTopClose size={16}/>{:else}<PanelTopOpen size={16}/>{/if}
 </button>
 <TaskActions {row}/>
 <button title={row.name||row.kind} class="plain heading" aria-expanded={expanded} onclick={()=>expanded=!expanded}>
  {row.name||(row.kind==='restore'?'Restore':'Backup')}
  {#if pct!==null}<strong>{pct}%</strong>{/if}
 </button>
 <small class="phase">{row.name?(row.kind==="backup"?"Backup":"Restore")+" · ":""}{row.disabled?'Disabled':status(run,row.kind==='backup')}</small>
 {#if expanded}
  <TaskBody {row}/>
  {#if run}<TaskProgress r={run}/>{/if}
 {:else}
  <TaskRibbon {row} r={run}/>
  {#if run?.error}<small class="run-error" role="alert">{run.error}</small>{/if}
 {/if}
</article>
<style>
 .record{position:relative;isolation:isolate}
 .toggle{float:right;margin:4px 5px 0 0}
 .heading{overflow-wrap:anywhere;max-width:100%;text-align:left;padding:8px 13px 0;color:var(--accent)}
 .phase{padding:1px 13px 6px}
 .inactive .heading{color:var(--muted)}
</style>
