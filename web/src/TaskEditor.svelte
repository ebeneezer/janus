<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
	import {onMount,setContext,untrack} from 'svelte'
	import {Copy,Pencil,X,ArrowLeft,ArrowRight} from '@lucide/svelte'
	import {type Edit,editing} from './editing.svelte'
	import {ui} from './state.svelte'
	import EditForm from './EditForm.svelte'
	import EditBrowser from './EditBrowser.svelte'
	let {edit}:{edit:Edit}=$props()
	setContext('task-editor',untrack(()=>edit))
	let panel:HTMLElement
	onMount(()=>{panel.scrollIntoView({block:'nearest'});panel.focus({preventScroll:true})})
</script>
<div class="zone details">
	<section class="editor" bind:this={panel} tabindex="-1">
		<h2 class="definition">
			{#if edit.copy}<Copy size={16}/>Duplicate{:else}<Pencil size={16}/>Edit{/if}
			{edit.backup?'backup':'restore'}
			<span class="crop">{edit.server} / {edit.repo}</span>
			<span class="spacer"></span>
			<button class="plain icon" title="Cancel editing" aria-label="Cancel editing" disabled={ui.busy}
				onclick={()=>editing.current=null}><X size={16}/></button>
		</h2>
		{#if edit.selecting}
			<div class="switches line">
				<button class="plain" onclick={()=>edit.selecting=false}><ArrowLeft size={16}/>Back</button>
				<small>{edit.items.size} selected</small>
				<span class="spacer"></span>
				<button class="new" disabled={!edit.items.size} onclick={()=>edit.selecting=false}>Target &amp; time <ArrowRight size={15}/></button>
			</div>
			{#key edit.repo}<EditBrowser {edit}/>{/key}
		{:else}
			<EditForm {edit}/>
		{/if}
	</section>
</div>
<style>.editor:focus{outline:none}</style>
