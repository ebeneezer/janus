<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
	import {request} from './api'
	import {timing,type Header,type Task} from './tasks'
	import {address} from './taskCommands'
 import {progress,status} from './runs.svelte'
 import TaskProgress from './TaskProgress.svelte'
	import {ui} from './state.svelte'
	import Items from './Items.svelte'
	import TaskActions from './TaskActions.svelte'
	let {row}:{row:Header}=$props()
	let expanded=$state(false)
 let run=$derived(progress(row))
</script>
<article class={['record',{inactive:row.disabled,expanded}]}>
	<TaskActions {row}/>
	<details bind:open={expanded}>
		<summary>{row.kind==='restore'?'Restore':'Backup'} · {row.server} · {row.count} selected
			{#if row.destination}<small class="crop" title={row.destination}>→ {row.destination}</small>{/if}
   <small>{row.disabled?'Disabled':status(run)}{#if run?.state!=="waiting"} · {timing(row)}{/if}</small>
		</summary>
		{#if expanded}
			<div class="pad stack">
				{#await request<Task>(address(row))}
					<small>Loading…</small>
				{:then task}
					{#if task.action.kind==='restore'}
						<Items items={task.action.items}/>
						<b>Restore to {ui.client?.host||location.hostname} · {task.action.target}</b>
					{:else}
						<b>{ui.client?.host||location.hostname} → {task.server} / {task.action.repo}</b>
						{#each task.action.paths as path}<div>{path}</div>{/each}
					{/if}
					{#if task.calendar?.kind==='cron'}
						<code>Cron · {task.calendar.expression}</code>
					{/if}

				{:catch}<small role="alert">Could not open the definition.</small>{/await}
			</div>
		{/if}
	</details>
 {#if run}<TaskProgress r={run}/>{/if}
</article>
