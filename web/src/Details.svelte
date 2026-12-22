<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
	import {Database,Settings, X} from '@lucide/svelte'
	import {ui} from './state.svelte'
	import {layout, persist,reset} from './layout.svelte'
	import Host from './Host.svelte'
	import Repository from './Repository.svelte'
	let selected=$derived(ui.repos.find(r=>r.name===ui.selected))
</script>
<div class="zone details">
	<section>
		{#if ui.settings}
			<h2><Settings size={17}/>Client settings<span class="spacer"></span>
				<button aria-label="Close settings" class="icon" onclick={()=>{ui.settings=false}}><X size={16}/></button>
			</h2>
			<div class="pad stack">
				<h3>Appearance</h3>
				<div class="line">
					{#each ['auto','light','dark'] as mode}
						<button aria-pressed={mode===layout.theme} onclick={()=>{layout.theme=mode;persist()}}>
							{mode==='auto'?'System':mode==='dark'?'Dark':'Light'}
						</button>
					{/each}
				</div>
				<p>Column widths and appearance are saved on this Janus client.</p>
				<button onclick={reset}>Reset layout and theme</button>
			</div>
		{/if}
		<div hidden={ui.settings}>
		{#if ui.panel==='host'}
			{#key ui.revision}<Host/>{/key}
		{:else}
			<h2><Database size={17}/>{selected?'Repository settings':'Add repository'}</h2>
			{#key ui.revision}<Repository value={selected}/>{/key}
		{/if}
		</div>
	</section>
</div>
