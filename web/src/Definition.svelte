<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
	import {ListChecks,ArrowRight,ArrowLeft} from '@lucide/svelte'
	import {untrack} from 'svelte'
	import Browser from './Browser.svelte'
	import Selection from './Selection.svelte'
	import Options from './Options.svelte'
	import {keysFor,countRepos} from './drafts.svelte'
	import {ui} from './state.svelte'
	let {server,repo}:{server:string,repo:string}=$props()
	let ctx=$state(untrack(()=>({server,repo,generation:''})))
	let keys=$derived(keysFor(server))
	let count=$derived(countRepos(keys))
	let backup=$state(false),next=$state(false)
</script>
<h2 class="definition"><ListChecks size={17}/>Task Definition <span class="crop" title={repo}>{repo}</span>
	<span class="spacer"></span>
	{#if keys.length&&!backup}<Selection {keys} {count}/>{/if}
</h2>
<div class="switches line">
	{#if next}
		<button class="plain" disabled={ui.busy} onclick={()=>next=false}><ArrowLeft size={16}/>Edit selection</button>
	{:else}
		<div class="types">
			<button aria-pressed={!backup} disabled={ui.busy} onclick={()=>backup=false}>Restore</button>
			<button aria-pressed={backup} disabled={ui.busy} onclick={()=>backup=true}>Backup</button>
		</div>
		{#if !backup}
			<span class="spacer"></span>
			<button class="new" disabled={!keys.length} onclick={()=>next=true}>Target &amp; time <ArrowRight size={15}/></button>
		{/if}
	{/if}
</div>
<div hidden={backup||next}><Browser {ctx}/></div>
{#if backup||next}
	<Options {server} {repo} {backup} {keys}/>
{/if}
