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
 let open=$state(false)
 let run=$derived(progress(row))
 let pct=$derived(percent(run))
 let note=$derived(warning(row,run))
 let kind=$derived(row.kind==='restore'?'Restore':'Backup')
 let eta=$state('—')
 $effect(()=>countdown(row.disabled||activity.offline?undefined:run,s=>eta=s))
 let label=$derived(open?'Minimize task':'Restore task')
</script>
<article class={['record',{inactive:row.disabled,expanded:open}]} aria-label={row.name||row.kind+' · '+row.server}>
 <TaskFill {pct} running={run?.state==='running'&&!run.waiting_for_repo}/>
 <button class="icon fold toggle" title={label} aria-label={label} aria-expanded={open} onclick={()=>open=!open}>
  {#if open}<PanelTopClose size={16}/>{:else}<PanelTopOpen size={16}/>{/if}
 </button>
 <TaskActions {row}/>
 <div class="summary">
  <button class="plain heading" aria-expanded={open} onclick={()=>open=!open}>
   {row.name||kind}
  </button>
  {#if note&&run?.state==='waiting'}<span class="warning">{note}</span>{/if}
  <small class="phase">
   <span class={{warning:note&&run?.state==='complete'}}>{row.name?kind+' · ':''}{status(row,run)}</span>
   <span>{#if pct!==null}<strong>{pct}%</strong> ·&nbsp;{/if}ETA {eta}</span>
  </small>
 </div>
 {#if open}
  <TaskBody {row} {run}/>
  {#if run}<TaskProgress r={run}/>{/if}
 {:else}
  <TaskRibbon {row} r={run}/>
  {#if run?.error}<small class="run-error" role="alert">{run.error}</small>{/if}
 {/if}
</article>
