<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
 import {PanelTopOpen,PanelTopClose} from '@lucide/svelte'
 import type {Header} from './tasks'
 import {activity,progress} from './runs.svelte'
 import {status,warning} from './runStatus'
 import {percent,countdown} from './taskStats'
 import TaskActions from './TaskActions.svelte'
 import TaskBody from './TaskBody.svelte'
 import TaskFill from './TaskFill.svelte'
 import TaskRibbon from './TaskRibbon.svelte'
 import TaskProgress from './TaskProgress.svelte'
 let {row}:{row:Header}=$props()
 let expanded=$state(false)
 let run=$derived(progress(row))
 let pct=$derived(percent(run))
 let note=$derived(warning(row,run))
 let eta=$state('—')
 $effect(()=>countdown(row.disabled||activity.offline?undefined:run,s=>eta=s))
 let label=$derived(expanded?'Minimize task':'Restore task')
</script>
<article class={['record',{inactive:row.disabled,expanded}]} aria-label={row.name||row.kind+' · '+row.server}>
 <TaskFill {pct} running={run?.state==='running'&&!run.waiting_for_repo}/>
 <button class="icon fold toggle" title={label} aria-label={label} aria-expanded={expanded} onclick={()=>expanded=!expanded}>
  {#if expanded}<PanelTopClose size={16}/>{:else}<PanelTopOpen size={16}/>{/if}
 </button>
 <TaskActions {row}/>
 <div class="summary">
  <button class="plain heading" aria-expanded={expanded} onclick={()=>expanded=!expanded}>
   {row.name||(row.kind==='restore'?'Restore':'Backup')}
  </button>
  <small class="phase">{row.name?(row.kind==='backup'?'Backup':'Restore')+' · ':''}{status(row,run)}
   {#if note}{run?.state==='waiting'?' · ':''}<span class="warning">{note}</span>{/if}
   {#if pct!==null}<strong>{pct}%</strong>{/if}
   <span class="eta"> · ETA {eta}</span>
  </small>
 </div>
 {#if expanded}
  <TaskBody {row} {run}/>
  {#if run}<TaskProgress r={run}/>{/if}
 {:else}
  <TaskRibbon {row} r={run}/>
  {#if run?.error}<small class="run-error" role="alert">{run.error}</small>{/if}
 {/if}
</article>
