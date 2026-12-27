<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
	import ArchiveList from './ArchiveList.svelte'
	import {parse} from './parse'
	import type {Context} from './catalog'
	let {ctx,apply,clear}:{ctx:Context,apply:(v:object)=>void,clear:()=>void}=$props()
	let message=$state('')
	function submit(e:SubmitEvent){
		e.preventDefault()
		try{
			const result=parse(new FormData(e.currentTarget as HTMLFormElement))
			message=''
			if(Object.keys(result).length)apply(result)
			else clear()
		}catch(e){message=(e as Error).message}
	}
</script>
<form class="criteria" onsubmit={submit}>
	<label>Name starts with<input name="name" maxlength="255" placeholder="File or folder name"/></label>
	<label>Path starts with<input name="path" maxlength="255" placeholder="home/"/></label>
	<label>Type<select name="kind"><option value="">All types</option><option value="8">File</option>
		<option value="4">Folder</option><option value="10">Symbolic link</option><option value="1">FIFO</option><option value="2">Character device</option><option value="6">Block device</option></select></label>
	<ArchiveList {ctx}/>
	{#each ['min','max'] as key}
		<label>Size {key==='min'?'from':'to'}
			<span class="bytes"><input name={key} type="number" min="0" step="any"/>
				<select name={key+'Unit'} aria-label={key+' unit'}>
					{#each ['B','kB','MB','GB','TB'] as unit,i}<option value={i}>{unit}</option>{/each}
				</select>
			</span>
		</label>
	{/each}
	{#each [['modified','Modified from'],['until','Modified to'],['saved','Backed up from'],['before','Backed up to']] as field}
		<label>{field[1]}<input name={field[0]} type="date"/></label>
	{/each}
	{#if message}<small role="alert">{message}</small>{/if}
	<div class="line"><button type="button" onclick={clear}>Reset</button><button class="primary">Apply filters</button></div>
</form>
