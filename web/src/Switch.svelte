<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
	import {editing} from './editing.svelte'
	import {ui} from './state.svelte'
	import {open,tree} from './servers.svelte'
	import {flush} from './draftSync'
	let {name}:{name:string}=$props()
	async function proceed(){
		ui.busy=true
		try{
			await flush(ui.active||tree.opened)
			editing.current=null
			open(name)
			tree.pending=''
		}catch{ui.error='Unable to save this draft. The server has not changed.'}
		finally{ui.busy=false}
	}
</script>
<svelte:window onkeydown={e=>{if(e.key==='Escape')tree.pending=''}}/>
<div class="confirm">
	{#if editing.current}Discard task edits and switch to {name}?
	{:else}Keep the draft on {ui.active||tree.opened} and switch to {name}?{/if}
	<div class="line">
		<button disabled={ui.busy} onclick={()=>tree.pending=''}>Stay</button>
		<button disabled={ui.busy} class="new" onclick={proceed}>Switch</button>
	</div>
</div>
<style>
	.confirm{padding:10px 12px;border-left:2px solid var(--accent);font-size:13px;overflow-wrap:anywhere}
	.line{margin-top:10px;gap:6px}
</style>
