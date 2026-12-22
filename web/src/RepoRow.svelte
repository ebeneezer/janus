<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
	import {editing} from './editing.svelte'
	import RepoStats from './RepoStats.svelte'
 import DeleteRepo from './DeleteRepo.svelte'
 import RepoIcon from './RepoIcon.svelte'
 import {ui,select} from './state.svelte'
	import {open,tree} from './servers.svelte'
	import {keysFor} from './drafts.svelte'
	import type {Repo} from './api'
	let {repo,focus}:{repo:Repo,focus:string}=$props()
	let edit=$derived(editing.current)
	let active=$derived(edit?edit.repo===repo.name:repo.name===ui.selected&&focus===ui.active)
	let count=$derived(edit?edit.entries(repo.name).length:keysFor(focus,repo.name).length)
	let name=$derived(repo.label||repo.name)
</script>
<div class="repo-line">
<button class="row" aria-pressed={active} aria-label={name} disabled={ui.busy}
	title={!edit&&active&&tree.remote?'Deselect '+name:name}
	onclick={()=>edit?edit.focus(repo.name):active&&tree.remote?open(focus):select(repo.name,focus)}>
	<RepoIcon server={focus} repo={repo.name}/><span class="body"><span class="crop">{name}</span>
  {#if tree.remote}<RepoStats stats={repo.metrics}/>
  {:else if repo.location}<small>{repo.location}</small>{/if}
 </span>
	<span class="spacer"></span>
	{#if count}<span class="badge" title={count+' selected'}>{count}</span>{/if}
</button>
{#if tree.remote}
 <DeleteRepo {repo} {focus} {active} disabled={!!edit||count>0}/>
{/if}
</div>
<style>
 .repo-line{display:flex;align-items:center;flex-wrap:wrap;border-radius:8px}
 .repo-line:hover,.repo-line:has([aria-pressed=true]){background:var(--pale)}
 .repo-line .row{background:transparent}
 .row{flex:1;min-width:0}

 .body{min-width:0}
 .crop{display:block}
	.badge{font-size:12px;border-radius:10px;padding:1px 7px;background:var(--pale);color:var(--accent)}
</style>
