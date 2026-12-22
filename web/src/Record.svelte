<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
	import {request} from './api'
	import {timing,type Header,type Task} from './tasks'
	import {url,refreshTasks} from './taskbar.svelte'
	import {ui} from './state.svelte'
	import Items from './Items.svelte'
	let {row}:{row:Header}=$props()
	let src=$derived(url+'/'+row.id+'?server='+encodeURIComponent(row.server))
	let expanded=$state(false),confirm=$state(false),error=$state('')
	async function remove(){
		try{await request(src,'DELETE');await refreshTasks()}
		catch{error='Could not remove this definition.'}
	}
</script>
<details class="record" bind:open={expanded} ontoggle={()=>confirm=false}>
	<summary>{row.kind==='restore'?'Restore':'Backup'} · {row.server} · {row.count} selected
		<small>Defined · {timing(row)}</small>
	</summary>
	{#if expanded}
		<div class="pad stack">
			{#await request<Task>(src)}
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
					<code style="overflow-wrap:anywhere">Cron · {task.calendar.expression}</code>
				{/if}
				<div class="line">
					<small>Execution is unavailable.</small><span class="spacer"></span>
					{#if confirm}<button onclick={()=>confirm=false}>Keep</button>{/if}
					<button class="danger" onclick={()=>confirm?remove():confirm=true}>
						{confirm?'Confirm removal':'Remove definition'}
					</button>
				</div>
			{:catch}<small>Could not open the definition.</small>{/await}
			{#if error}<small role="alert">{error}</small>{/if}
		</div>
	{/if}
</details>
