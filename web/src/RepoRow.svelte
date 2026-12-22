<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
	import {editing} from './editing.svelte'
	import {progress,details} from './indexing.svelte'
	import {Database,LoaderCircle,TriangleAlert} from '@lucide/svelte'
	import {ui,select} from './state.svelte'
	import {open,tree} from './servers.svelte'
	import {keysFor} from './drafts.svelte'
	import type {Repo} from './api'
	let {repo,focus}:{repo:Repo,focus:string}=$props()
	let edit=$derived(editing.current)
	let active=$derived(edit?edit.repo===repo.name:repo.name===ui.selected&&focus===ui.active)
	let count=$derived(edit?edit.entries(repo.name).length:keysFor(focus,repo.name).length)
	let name=$derived(repo.label||repo.name)
	let row=$derived(progress.server===focus?progress.info?.repositories[repo.name]:undefined)
</script>
<button class="row" aria-pressed={active} aria-label={name} disabled={ui.busy}
	title={!edit&&active&&tree.remote?'Deselect '+name:name}
	onclick={()=>edit?edit.focus(repo.name):active&&tree.remote?open(focus):select(repo.name,focus)}>
	<span title={details(row)}>
		{#if row?.stage==='checking'}<i aria-label="Checking catalog"><LoaderCircle size={17}/></i>
		{:else if row?.stage==='retry'}<TriangleAlert size={17} color="var(--danger)"/>
		{:else}<Database size={17}/>{/if}
	</span><span class="crop">{name}{#if repo.location}<small>{repo.location}</small>{/if}</span>
	<span class="spacer"></span>
	{#if count}<span class="badge" title={count+' selected'}>{count}</span>{/if}
</button>
<style>
	i{display:flex;color:var(--accent)}
	@media(prefers-reduced-motion:no-preference){i{animation:turn 1s linear infinite}}
	@keyframes turn{to{transform:rotate(360deg)}}
	.badge{font-size:12px;border-radius:10px;padding:1px 7px;background:var(--pale);color:var(--accent)}
</style>
