<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
	import {onMount} from 'svelte'
	import {ChevronDown,ChevronUp} from '@lucide/svelte'
	import type {Interfaces} from './interfaces.svelte'
	import InterfaceChoices from './InterfaceChoices.svelte'
	import './picker.css'
	let {p}:{p:Interfaces}=$props()
	let binding=$derived(p.current)
	let label=$derived(binding?.selected?.join(', ')??'All interfaces')
	onMount(()=>{void p.update()})
</script>

<div class="stack">
	<div class="line">
		<h3 id="web-interfaces">Web UI interfaces</h3>
		<span class="spacer"></span>
		{#if binding}<small>Port {binding.port}</small>{/if}
	</div>
	{#if binding}
		<div>
			<button class="select" bind:this={p.button} disabled={binding.fixed||p.busy}
				aria-expanded={p.open} aria-labelledby="web-interfaces binding"
				onclick={()=>p.open?p.close():p.expand()}>
				<span id="binding">{label||'Fixed binding'}</span>
				{#if p.open}<ChevronUp size={16}/>{:else}<ChevronDown size={16}/>{/if}
			</button>
			{#if p.open}<InterfaceChoices {p}/>{/if}
		</div>
		{#if binding.fixed}<p>The current binding cannot be changed here.</p>
		{:else if binding.tailscale&&!p.open}<p>Tailscale only</p>{/if}
	{:else if p.busy}<p role="status">Loading…</p>{/if}
	{#if p.error}
		<small role="alert">{p.error}</small>
		<button onclick={()=>p.update()}>Reload interfaces</button>
	{/if}
</div>
<style>
	.stack{border-top:1px solid var(--line);padding-top:14px;gap:9px;overflow-wrap:anywhere}
	.select{justify-content:space-between;width:100%;text-align:left}
</style>
