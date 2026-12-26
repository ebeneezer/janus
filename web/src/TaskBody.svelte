<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
 import {request} from './api'
 import {type Header,type Task,timing} from './tasks'
 import {address} from './taskCommands'
 import {ui} from './state.svelte'
 import Items from './Items.svelte'
 import type {Run} from './runs.svelte'
 import {backupChanges} from './runStatus'
 import BackupChanges from './BackupChanges.svelte'
 let {row,run}:{row:Header,run?:Run}=$props()
 let changes=$derived(backupChanges(row,run))
 let url=$derived(address(row))
 let task=$derived(request<Task>(url))
</script>
<div class="pad stack">
 <small>{row.server} · {row.count} selected · {timing(row)}</small>
 {#await task}
  <small>Loading…</small>
 {:then task}
  {#if task.action.kind==='restore'}
   <Items items={task.action.items}/>
   <b>Restore to {ui.client?.host||location.hostname} · {task.action.target}</b>
  {:else}
   <b>{ui.client?.host||location.hostname} → {task.server} / {task.action.repo}</b>
   {#each task.action.paths as path}<div>{path}</div>{/each}
  {/if}
  {#if task.calendar?.kind==='cron'}<code>Cron · {task.calendar.expression}</code>{/if}
 {:catch}<small role="alert">Could not open the definition.</small>{/await}
 {#if changes}<BackupChanges {changes} bytes={run?.bytes}/>{/if}
</div>
