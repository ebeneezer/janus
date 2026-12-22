<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
	import {untrack} from 'svelte'
	import {Check,Trash2} from '@lucide/svelte'
	import type {Repo} from './api'
	import {tree} from './servers.svelte'
	import {ui,change} from './state.svelte'
	import Fields from './Fields.svelte'
	let {value}:{value?:Repo}=$props()
	let draft=$state<Repo>(untrack(()=>value?{...value}:{schema_version:1,name:'',location:'',server:tree.all.find(s=>s.name===tree.opened)?.name}))
	let confirm=$state(false)
	function save(e:SubmitEvent) {
		e.preventDefault()
		const r={...draft, name:draft.name.trim(), location:draft.location.trim()}
		try {
			const u=new URL(r.location)
			if (u.password || !['file:','ssh:','borg:','sftp:'].includes(u.protocol)) throw new Error()
		} catch {
			ui.error='Use a file, ssh, borg or sftp URL without a password.'
			return
		}
		void change(r)
	}
</script>
<form onsubmit={save} oninput={()=>{ui.error=ui.message=''}}>
	<fieldset class="pad stack" disabled={ui.busy||!ui.online}>
		{#if confirm && value}
			<h3>Remove {value.name}?</h3>
			<p>Only this connection will be removed. The backup archives remain intact.</p>
			<div class="line">
				<button type="button" onclick={()=>confirm=false}>Cancel</button>
				<button class="danger" type="button" onclick={()=>change(value!,true)}>Remove connection</button>
			</div>
		{:else}
			<Fields bind:draft locked={!!value}/>
			<div class="line">
				{#if value}<button type="button" class="danger" onclick={()=>confirm=true}><Trash2 size={15}/>Remove</button>{/if}
				<span class="spacer"></span>
				<button class="primary"><Check size={16}/>{ui.busy?'Saving…':value?'Save changes':'Save repository'}</button>
			</div>
			{#if ui.message}<small role="status">{ui.message}</small>{/if}
		{/if}
	</fieldset>
</form>
