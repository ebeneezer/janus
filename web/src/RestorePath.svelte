<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
	import {Check} from '@lucide/svelte'
	import {request} from './api'
	import type {Picker} from './picker.svelte'
	let {p,close}:{p:Picker,close:(s?:string)=>void}=$props()
	let busy=$state(false),error=$state('')
	let target=$derived(p.suffix?p.path.replace(/\/$/,'')+'/'+p.suffix:p.path)
	async function apply(){
		const path=target
		busy=true
		try{
			if(p.suffix)await request('client/paths','POST',{path,backup:false,plan:true})
			if(path===target)close(path)
		}catch{error=path}
		finally{busy=false}
	}
</script>
{#if p.path}
	<label>Subfolder (optional)
		<input bind:value={p.suffix} placeholder="e.g. projects/recovered" maxlength="4095"/>
	</label>
	<b>{target}</b>
	{#if error===target}
		<small role="alert">Invalid folder. Check the name and avoid links or relative path segments.</small>
	{:else if p.suffix}
		<small>New folders are planned for restore only.</small>
	{:else if p.page}
		<small>{p.page.writable?'Writable':'Read only now · access will be checked at execution'}</small>
	{/if}
{/if}
<div class="line actions">
	<span class="spacer"></span>
	<button type="button" onclick={()=>close()}>Cancel</button>
	<button type="button" class="primary" disabled={busy||!p.path||!p.page} onclick={apply}>
		<Check size={15}/>Use folder
	</button>
</div>
<style>
	b{font-size:13px;white-space:pre-wrap;overflow-wrap:anywhere;color:var(--accent)}
</style>
