<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
	import {tick} from 'svelte'
	import {FolderOpen} from '@lucide/svelte'
	import LocalPicker from './LocalPicker.svelte'
	import BackupSize,{bindTarget} from "./BackupSize.svelte"
	let {server,repo,host,backup,path=$bindable(),picking=$bindable()}:
		{server:string,repo:string,host:string,backup:boolean,path:string,picking:boolean}=$props()
	bindTarget(()=>({server,repo}))
	let browse=$state<HTMLButtonElement>()
	async function close(value?:string){
		if(value!==undefined)path=value
		picking=false
		await tick()
		browse?.focus({preventScroll:true})
	}
	let title=$derived((backup?'Backup sources on ':'Restore to ')+host)
</script>
<div>
	<b>{title}</b>
	{#if picking}
		<LocalPicker {backup} initial={path} {close}/>
	{:else}
		<div class="localpath">
			{#if backup}
				<textarea bind:value={path} required rows="3" aria-label={title} placeholder="One absolute path per line"></textarea>
			{:else}
				<input required bind:value={path} aria-label={title} placeholder="Absolute destination folder" maxlength="4096"/>
			{/if}
			<button type="button" class="new" bind:this={browse} onclick={()=>picking=true}>
				<FolderOpen size={16}/>Browse
			</button>
		</div>
		{#if backup}<BackupSize paths={path}/>{/if}
		{#if !backup}<small>Keep folder structure. Existing files can be replaced.</small>{/if}
	{/if}
</div>
<style>
	b{font-size:13px}
	.localpath{display:flex;align-items:start;gap:8px;margin:7px 0}
	button{min-height:42px}
	input,textarea{min-width:0;flex:1}
</style>
