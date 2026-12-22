<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
	import {onMount} from 'svelte'
	import {ListChecks} from '@lucide/svelte'
	import {bar,refreshTasks} from './taskbar.svelte'
	import Record from './Record.svelte'
	onMount(()=>{void refreshTasks()})
</script>
<footer class="tasklist">
	<div class="task"><b><ListChecks size={17}/>Tasks</b></div>
	{#if bar.error}
		<button onclick={refreshTasks}>{bar.error} Retry</button>
	{:else}
		{#each bar.items as row (row.id)}<Record {row}/>
		{:else}<small>No tasks defined</small>{/each}
	{/if}
</footer>
