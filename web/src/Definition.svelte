<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
	import {ListChecks,ArrowRight,ArrowLeft} from '@lucide/svelte'
	import {untrack,tick} from 'svelte'
	import Browser from './Browser.svelte'
	import Selection from './Selection.svelte'
	import Options from './Options.svelte'
	import {keysFor,countRepos} from './drafts.svelte'
	import {ui} from './state.svelte'
	import './turn.css'
	let {server,repo}:{server:string,repo:string}=$props()
	let ctx=$state(untrack(()=>({server,repo,generation:''})))
	let keys=$derived(keysFor(server))
	let count=$derived(countRepos(keys))
	let backup=$state(false),next=$state<boolean|null>(null)
	let back:HTMLButtonElement,go=$state<HTMLButtonElement>()
	async function turn(forward:boolean){
		next=forward
		await tick()
		const el=forward?back:go
		el?.focus({preventScroll:true})
	}
</script>
<h2 class="definition"><ListChecks size={17}/>Task Definition <span class="crop" title={repo}>{repo}</span>
	<span class="spacer"></span>
	{#if keys.length&&!backup}<Selection {keys} {count}/>{/if}
</h2>
<div class="pages">
	<div class={["track",{next}]}>
		<div inert={!!next}>
			<div class="switches line">
				<div class="types">
					<button aria-pressed={!backup} onclick={()=>backup=false}>Restore</button>
					<button aria-pressed={backup} onclick={()=>backup=true}>Backup</button>
				</div>
				{#if !backup}
					<span class="spacer"></span>
					<button class="new" bind:this={go} disabled={!keys.length} onclick={()=>turn(true)}>Target &amp; time <ArrowRight size={15}/></button>
				{/if}
			</div>
			<div hidden={backup}><Browser {ctx}/></div>
			{#if backup}<Options {server} {repo} {backup} {keys}/>{/if}
		</div>
		<div inert={!next}>
			<div class="switches line">
				<button class="plain" bind:this={back} disabled={ui.busy} onclick={()=>turn(false)}><ArrowLeft size={16}/>Edit selection</button>
			</div>
			{#if !backup&&next!==null}<Options {server} {repo} backup={false} {keys}/>{/if}
		</div>
	</div>
</div>
