<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
	import {Plus, Trees, Search, PanelLeftOpen} from '@lucide/svelte'
	import {ui} from './state.svelte'
	import {tree,open,root} from './servers.svelte'
	import Tree from './Tree.svelte'
	let groups=$derived.by(()=>{
		const map=new Map(tree.all.map(s=>[s.name,[] as typeof ui.repos] as const))
		for (const r of ui.repos) {
			const key=root(r)
			if(!map.has(key))map.set(key,[])
			map.get(key)!.push(r)
		}
		return [...map].sort(([a],[b])=>a.localeCompare(b))
	})
</script>
<aside class="zone forest">
	<section>
		<h2><Trees size={17}/><span class="wide">Backup forest</span>
			<span class="spacer wide"></span>
			{#if ui.active}<button class="icon" title="Show all hosts" aria-label="Show all hosts" onclick={()=>open(ui.active)}><PanelLeftOpen size={16}/></button>{/if}
		</h2>
		<div class="pad stack">
			{#if groups.length}
				<label class="search wide"><Search size={15}/><input type="search" placeholder="Filter hosts" bind:value={ui.query}/></label>
				{#each groups.filter(([x])=>x.toLowerCase().includes(ui.query.toLowerCase())) as [name,repos]}
					<Tree {name} {repos}/>
				{:else}<small>No matches</small>{/each}
			{:else}
				<p>{ui.loading?'Loading…':ui.online?'No hosts configured.':'Connection unavailable.'}</p>
			{/if}
			<button class="new" title="Add host" aria-label="Add host" disabled={ui.busy} onclick={()=>open('')}>
				<Plus size={16}/><span class="wide">Add host</span>
			</button>
		</div>
	</section>
</aside>
