<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
	import {untrack} from 'svelte'
	import {ui} from './state.svelte'
	import {draftFor} from './drafts.svelte'
	import {define} from './define'
	import {supportsBackup,available} from './peers'
	import {itemFor} from './tasks'
	import PathField from './PathField.svelte'
	import Schedule from './Schedule.svelte'
	import Items from './Items.svelte'
	let {server,repo,backup,keys}:{server:string,repo:string,backup:boolean,keys:string[]}=$props()
	let draft=untrack(()=>draftFor(server,backup?repo:undefined))
	let picking=$state(false)
	let error=$state('')
	let host=$derived(ui.client?.host||location.hostname)
	async function save(e:SubmitEvent){
		e.preventDefault()
		if(picking)return
		error=''
		try{await define(server,repo,backup,draft,keys)}
		catch(e){error=(e as Error).message}
	}
</script>
{#if backup&&!supportsBackup(server)}<p class="pad">Backups require an available Borg server.</p>{:else}
<form onsubmit={save}>
	<fieldset class="pad stack" disabled={ui.busy||!available(server)}>
		{#if !backup}<Items items={keys.map(itemFor)}/>{/if}
		{#if !picking}<label>Task name<input maxlength="100" placeholder="Optional" bind:value={draft.name}/></label>{/if}
		<PathField {server} {repo} {host} {backup} bind:path={draft.path} bind:picking/>
		{#if !picking}
			{#if backup}<div>Destination · {server} / {repo}</div>{/if}
			<Schedule {draft}/>
			{#if error}<small role="alert">{error}</small>{/if}
			<div class="line">
				<small>{backup?"Creates a new archive.":"Start from Tasks. Existing files will be replaced."}</small>
				<span class="spacer"></span>
				<button class="primary" disabled={!backup&&!keys.length}>{ui.busy?'Saving…':backup?(draft.delay?'Schedule backup':'Start now'):'Save definition'}</button>
			</div>
		{/if}
	</fieldset>
</form>
{/if}
