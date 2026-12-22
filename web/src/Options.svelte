<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
	import {untrack} from 'svelte'
	import {ui} from './state.svelte'
	import {draftFor} from './drafts.svelte'
	import {define} from './define'
	import {itemFor} from './tasks'
	import Schedule from './Schedule.svelte'
	import Items from './Items.svelte'
	let {server,repo,backup,keys}:{server:string,repo:string,backup:boolean,keys:string[]}=$props()
	let draft=untrack(()=>draftFor(server,backup?repo:undefined))
	let error=$state('')
	let host=$derived(ui.client?.host||location.hostname)
	async function save(e:SubmitEvent){
		e.preventDefault()
		error=''
		try{await define(server,repo,backup,draft,keys)}
		catch(e){error=(e as Error).message}
	}
</script>
<form onsubmit={save}>
	<fieldset class="pad stack" disabled={ui.busy}>
		{#if backup}
			<label>Backup sources on {host}
				<textarea bind:value={draft.path} required rows="4" placeholder="One absolute path per line"></textarea>
			</label>
			<div>Destination · {server} / {repo}</div>
		{:else}
			<Items items={keys.map(itemFor)}/>
			<label>Restore to {host}
				<input required bind:value={draft.path} placeholder="Absolute destination folder" maxlength="4096"/>
				<small>Keep folder structure. Stop on conflicts.</small>
			</label>
		{/if}
		<Schedule {draft}/>
		{#if error}<small role="alert">{error}</small>{/if}
		<div class="line">
			<small>Definitions only. Execution is unavailable.</small>
			<span class="spacer"></span>
			<button class="primary" disabled={!backup&&!keys.length}>{ui.busy?'Saving…':'Save definition'}</button>
		</div>
	</fieldset>
</form>
