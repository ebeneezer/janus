<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
	import {Database,Check} from '@lucide/svelte'
	import {ui,select} from './state.svelte'
	import {open,tree} from './servers.svelte'
	import {keysFor} from './drafts.svelte'
	import type {Repo} from './api'
	let {repo,focus}:{repo:Repo,focus:string}=$props()
	let active=$derived(repo.name===ui.selected&&focus===ui.active)
	let count=$derived(keysFor(focus,repo.name).length)
	let name=$derived(repo.label||repo.name)
</script>
<button class="row" aria-pressed={active} aria-label={name} disabled={ui.busy}
	title={active&&tree.remote?'Deselect '+name:name}
	onclick={()=>active&&tree.remote?open(focus):select(repo.name,focus)}>
	<Database size={17}/><span class="crop">{name}{#if repo.location}<small>{repo.location}</small>{/if}</span>
	<span class="spacer"></span>
	{#if count}<span class="badge" title={count+' selected'}>{count}</span>{/if}
	{#if active}<Check size={16}/>{/if}
</button>
<style>
	.badge{font-size:12px;border-radius:10px;padding:1px 7px;background:var(--pale);color:var(--accent)}
</style>
