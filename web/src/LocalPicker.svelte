<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
	import {untrack,onMount} from 'svelte'
	import {ChevronRight,HardDrive,Check} from '@lucide/svelte'
	import {Picker} from './picker.svelte'
	import LocalRows from './LocalRows.svelte'
	import LocalSelection from './LocalSelection.svelte'
	import RestorePath from './RestorePath.svelte'
	import './picker.css'
	let {initial,backup,close}:{initial:string,backup:boolean,close:(s?:string)=>void}=$props()
	const p=untrack(()=>new Picker(backup,initial))
	let home:HTMLButtonElement
	$effect(()=>p.load())
	onMount(()=>home.focus({preventScroll:true}))
</script>
<div class="picker">
	<div class="line trail">
		<button type="button" class="plain" bind:this={home} onclick={()=>p.open('')}>
			<HardDrive size={16}/>{p.page?.root==='/'?'Filesystem':'Locations'}
		</button>
		{#each p.crumbs as path,i}
			<ChevronRight size={14}/>
			<button type="button" class="plain" title={path} onclick={()=>p.open(path)}>
				{i?path.split('/').at(-1):path}
			</button>
		{/each}
	</div>
	{#if p.path}
		<input type="search" placeholder="Filter this folder" aria-label="Filter this folder"
			value={p.filter} oninput={e=>p.open(p.path,e.currentTarget.value)}/>
	{/if}
	<LocalRows {p}/>
	{#if backup}
		{#if p.selected.length}<LocalSelection {p}/>{/if}
		<div class="line actions">
			<span class="spacer"></span>
			<button type="button" onclick={()=>close()}>Cancel</button>
			<button type="button" class="primary" disabled={!p.selected.length} onclick={()=>close(p.selected.join('\n'))}>
				<Check size={15}/>Use selection
			</button>
		</div>
	{:else}
		<RestorePath {p} {close}/>
	{/if}
</div>
