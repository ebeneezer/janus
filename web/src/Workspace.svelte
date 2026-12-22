<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
	import {Layers, Database} from '@lucide/svelte'
	import {root,tree} from './servers.svelte'
	import {ui,select} from './state.svelte'
	let focus=$derived(ui.active||tree.opened)
	let repos=$derived(focus ? ui.repos.filter(r=>root(r)===focus) : [])
	let filter=$state('')
	$effect(()=>{void focus; filter=''})
</script>
<div class="zone workspace">
	<section>
		<h2><Layers size={17}/>Workspace</h2>
		<div class="pad stack">
			{#if focus}
				<div class="label">{focus}<span>{repos.length}</span></div>
				<button class="new" disabled={ui.busy} onclick={()=>{tree.opened=focus;select('')}}>+ Add repository</button>
				{#if repos.length}
					<input type="search" placeholder="Filter repositories" bind:value={filter}/>
					{#each repos.filter(r=>(r.name+' '+(r.label||'')).toLowerCase().includes(filter.toLowerCase())) as r}
						<button class="row" aria-pressed={r.name===ui.selected} disabled={ui.busy} onclick={()=>select(r.name)}>
							<Database size={17}/><span class="crop">{r.label||r.name}<small>{r.location}</small></span>
						</button>
					{:else}<small>No matches</small>{/each}
				{:else}
					<small>No repositories configured for this host.</small>
				{/if}
			{:else}
				<small>{ui.loading?'Loading…':'Select a Borg host in the backup forest.'}</small>
			{/if}
		</div>
	</section>
</div>
