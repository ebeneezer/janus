<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
 import {onMount} from 'svelte'
 import {observe} from './runs.svelte'
 import {ListChecks,RefreshCw} from '@lucide/svelte'
 import {bar,refreshTasks} from './taskbar.svelte'
 import {visible,editing} from './editing.svelte'
 import './records.css'
 import TaskRecord from './Record.svelte'
 onMount(()=>{void refreshTasks();return observe()})
</script>
<footer class="zone tasklist">
 <section aria-labelledby="task-title">
  <h2 id="task-title">
   <ListChecks size={17}/>Tasks
   <span class="spacer"></span>
   <button class="icon fold" title="Refresh task list" aria-label="Refresh task list" onclick={refreshTasks}><RefreshCw size={16}/></button>
  </h2>
  <div class="task-grid pad">
   {#if bar.error}
    <button onclick={refreshTasks}>{bar.error} Retry</button>
   {:else}
    {#each bar.items.filter(visible) as row (row.server+':'+row.id+':'+row.revision)}
     <TaskRecord {row}/>
    {:else}
     <small>{editing.current?'Editing task…':'No tasks defined'}</small>
    {/each}
   {/if}
  </div>
 </section>
</footer>
