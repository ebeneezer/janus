<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
	import {editing} from './editing.svelte'
	import ServerStatus from './ServerStatus.svelte'
	import RepoRow from './RepoRow.svelte'
	import {Layers} from '@lucide/svelte'
	import {root,tree} from './servers.svelte'
	import {ui,select} from './state.svelte'
	let focus=$derived(editing.current?.server||ui.active||tree.opened)
	let repos=$derived(focus ? ui.repos.filter(r=>root(r)===focus) : [])
	let filter=$state('')
	$effect(()=>{void focus; filter=''})
</script>
<div class="zone workspace">
	<section>
		<h2><Layers size={17}/>Repositories</h2>
		<div class="pad stack">
			{#if focus}
				{#if tree.remote}<ServerStatus count={repos.length}/>
				{:else}<div class="label">{focus}<span>{repos.length}</span></div>{/if}
				{#if !tree.remote}<button class="new" disabled={ui.busy} onclick={()=>{tree.opened=focus;select('')}}>+ Add repository</button>{/if}
				{#if repos.length}
					<input type="search" placeholder="Filter repositories" bind:value={filter}/>
					{#each repos.filter(r=>(r.name+' '+(r.label||'')).toLowerCase().includes(filter.toLowerCase())) as r}
						<RepoRow repo={r} {focus}/>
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
