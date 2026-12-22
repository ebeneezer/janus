<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
	import {onMount} from 'svelte'
 import {observe} from './runs.svelte'
	import {ListChecks} from '@lucide/svelte'
	import {RefreshCw} from '@lucide/svelte'
	import {bar,refreshTasks} from './taskbar.svelte'
	import {visible,editing} from './editing.svelte'
	import './records.css'
	import Record from './Record.svelte'
	onMount(()=>{void refreshTasks();return observe()})
</script>
<footer class="tasklist">
	<div class="task"><b><ListChecks size={17}/>Tasks</b><button class="icon fold" title="Refresh task list" aria-label="Refresh task list" onclick={refreshTasks}><RefreshCw size={15}/></button></div>
	{#if bar.error}
		<button onclick={refreshTasks}>{bar.error} Retry</button>
	{:else}
		{#each bar.items.filter(visible) as row (row.server+':'+row.id+':'+row.revision)}<Record {row}/>
		{:else}<small>{editing.current?'Editing task…':'No tasks defined'}</small>{/each}
	{/if}
</footer>
