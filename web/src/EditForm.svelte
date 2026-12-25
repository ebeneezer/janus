<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
	import {ArrowLeft} from '@lucide/svelte'
	import {ui} from './state.svelte'
	import type {Edit} from './editing.svelte'
	import {saveEdit} from './editSave'
	import PathField from './PathField.svelte'
	import Items from './Items.svelte'
	import Schedule from './Schedule.svelte'
	let {edit}:{edit:Edit}=$props()
	let error=$state(''),picking=$state(false)
	async function save(e:SubmitEvent){
		e.preventDefault()
		if(ui.busy||picking)return
		ui.busy=true
		error=''
		try{await saveEdit(edit)}
		catch(e){error=(e as Error).message}
		finally{ui.busy=false}
	}
	function remove(i:number){
		edit.items.delete([...edit.items.keys()][i])
	}
</script>
<form onsubmit={save}>
	<fieldset class="stack pad" disabled={ui.busy}>
		{#if !edit.backup&&!picking}
			<div class="line">
				<button type="button" class="new step" onclick={()=>edit.selecting=true}><ArrowLeft size={15}/>Edit selection</button>
				<small>{edit.items.size} selected</small>
			</div>
			<Items items={[...edit.items.values()]} {remove}/>
		{/if}
		{#if !picking}<label>Task name<input maxlength="100" placeholder="Optional" bind:value={edit.draft.name}/></label>{/if}
		<PathField server={edit.server} repo={edit.repo} host={ui.client?.host||location.hostname} backup={edit.backup} bind:path={edit.draft.path} bind:picking/>
		{#if !picking}
			{#if edit.backup}<div>Destination · {edit.server} / {edit.repo}</div>{/if}
			<Schedule draft={edit.draft}/>
			{#if error}<small role="alert">{error}</small>{/if}
			<div class="line">
				{#if !edit.activate}
					<small>{edit.row.disabled?'Disabled':'Defined'} · Save before starting.</small>
				{:else if !edit.backup}
					<small>Restoring may replace existing files.</small>
				{/if}
				<span class="spacer"></span>
				<button class="primary" disabled={!edit.backup&&!edit.items.size}>{ui.busy?'Saving…':edit.copy?'Save copy':'Save changes'}</button>
			</div>
		{/if}
	</fieldset>
</form>
