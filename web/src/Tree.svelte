<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
	import {Server,Database,ChevronDown,ChevronRight} from '@lucide/svelte'
	import {tree,open} from './servers.svelte'
	import {ui,select} from './state.svelte'
	import type {Repo} from './api'
	let {name,repos}:{name:string,repos:Repo[]}=$props()
	let expanded=$derived(tree.opened===name && !ui.active)
	let source=$derived(tree.all.find(s=>s.name===name))
</script>
<div>
	<button class="row" title={name} aria-label={name} aria-expanded={expanded} aria-pressed={ui.active===name||expanded}
		disabled={ui.busy} onclick={()=>{if(expanded)tree.opened='';else open(name)}}>
		<span class="tile"><Server size={18}/></span>
		<span class="wide crop">{name}<small>{repos.length} {repos.length===1?'repository':'repositories'}
			{source?.borg_version?' · Borg '+(source.borg_version==='1'?'1.4':'2.x'):''}</small></span>
		<span class="wide">{#if expanded}<ChevronDown size={14}/>{:else}<ChevronRight size={14}/>{/if}</span>
	</button>
	{#if expanded}
		<div class="branches">
			{#each repos as repo}
				<button class="row" disabled={ui.busy} onclick={()=>select(repo.name,name)}>
					<Database size={14}/><span class="crop">{repo.label||repo.name}</span>
				</button>
			{/each}
		</div>
	{/if}
</div>
<style>
	.branches{border-left:1px solid var(--line);margin:5px 0 0 24px;padding-left:6px}
	.row{justify-content:flex-start}
	.wide:last-child{margin-left:auto}
</style>
