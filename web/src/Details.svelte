<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
	import {Database} from '@lucide/svelte'
	import {ui} from './state.svelte'
	import {tree} from './servers.svelte'
	import Host from './Host.svelte'
	import Repository from './Repository.svelte'
	import Definition from './Definition.svelte'
	let selected=$derived(ui.repos.find(r=>r.name===ui.selected&&(!tree.remote||r.server===ui.active)))
</script>
{#if !tree.remote||selected}
	<div class="zone details">
		<section>
			{#if tree.remote}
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
