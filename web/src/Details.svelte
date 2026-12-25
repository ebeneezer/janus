<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
	import {editing} from './editing.svelte'
	import {Database} from '@lucide/svelte'
	import {ui} from './state.svelte'
	import {tree} from './servers.svelte'
	import Host from './Host.svelte'
	import Repository from './Repository.svelte'
	import TaskEditor from './TaskEditor.svelte'
	import Definition from './Definition.svelte'
	import AndroidCatalog from './AndroidCatalog.svelte'
	let selected=$derived(ui.repos.find(r=>r.name===ui.selected&&(!tree.remote||r.server===ui.active)))
	let panel=$state<HTMLElement>()
	$effect(()=>{
		if(ui.selected&&tree.remote&&matchMedia("(max-width:1000px)").matches)
			panel?.scrollIntoView({block:"start"})
	})
</script>
{#if editing.current}<TaskEditor edit={editing.current}/>{/if}
{#if !tree.remote||selected}
	<div class="zone details" hidden={!!editing.current}>
		<section bind:this={panel}>
			{#if ui.client?.android}
				{#key ui.revision}<AndroidCatalog server={ui.active} repo={ui.selected}/>{/key}
			{:else if tree.remote}
				{#key ui.revision}<Definition server={ui.active} repo={ui.selected}/>{/key}
			{:else if ui.panel==='host'}
				{#key ui.revision}<Host/>{/key}
			{:else}
				<h2><Database size={17}/>{selected?'Repository settings':'Add repository'}</h2>
				{#key ui.revision}<Repository value={selected}/>{/key}
			{/if}
		</section>
	</div>
{/if}
