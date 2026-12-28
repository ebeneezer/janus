<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
	import {onMount} from 'svelte'
	import {Settings,X} from '@lucide/svelte'
	import AddServer from './AddServer.svelte'
	import {tree} from './servers.svelte'
	import InterfacePicker from './InterfacePicker.svelte'
	import UpdateInterval from './UpdateInterval.svelte'
	import BrowserRequest from './BrowserRequest.svelte'
	import {Interfaces} from './interfaces.svelte'
	import {ui} from './state.svelte'
	import {layout,persist,reset} from './layout.svelte'
	const network=new Interfaces()
	let dialog:HTMLDialogElement
	onMount(()=>dialog.showModal())
</script>
<dialog bind:this={dialog} aria-labelledby="preferences"
	oncancel={e=>{if(network.open){e.preventDefault();network.close()}}}
	onclose={()=>ui.settings=false}>
	<h2 id="preferences"><Settings size={17}/>Client settings<span class="spacer"></span>
		<button aria-label="Close settings" class="icon" disabled={network.busy&&network.open} onclick={()=>dialog.close()}><X size={16}/></button>
	</h2>
	<div class="pad stack">
		{#each ui.browsers as entry (entry.id)}<BrowserRequest {entry}/>{/each}
		{#if ui.client&&tree.all.length}<AddServer/>{/if}
		<h3>Appearance</h3>
		<div class="line">
			{#each ['auto','light','dark'] as mode}
				<button aria-pressed={mode===layout.theme} onclick={()=>{layout.theme=mode;persist()}}>
					{mode==='auto'?'System':mode==='dark'?'Dark':'Light'}
				</button>
			{/each}
		</div>
		<p>Column widths and appearance are saved in your Hive for this device.</p>
		<button onclick={reset}>Reset layout and theme</button>
		<UpdateInterval/>
		<InterfacePicker p={network}/>
	</div>
</dialog>
<style>
	dialog{width:min(400px,94vw);scroll-padding-top:55px;padding:0;color:var(--ink);background:var(--paper);
		border:1px solid var(--line);border-radius:13px;box-shadow:var(--shadow)}
	h2{position:sticky;top:0;z-index:1;background:var(--paper)}
	dialog::backdrop{background:#10181366}
</style>
