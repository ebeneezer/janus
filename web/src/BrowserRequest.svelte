<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
	import {request} from './api'
	import {ui,type BrowserAccess} from './state.svelte'
	let {entry}:{entry:BrowserAccess}=$props()
	let busy=$state(false),failed=$state(false)
	async function decide(allow:boolean){
		if(busy)return
		const {id}=entry
		busy=true
		failed=false
		try{
			await request('client/browser/decide','POST',{id,allow})
			ui.browsers=ui.browsers.filter(item=>item.id!==id)
		}catch{failed=true}
		finally{busy=false}
	}
</script>

<div class="access stack" aria-live="polite">
	<h3>Allow this browser to access Janus?</h3>
	<p>Client <strong><bdi>{entry.client}</bdi></strong><br>
		Source IP <bdi>{entry.peer}</bdi></p>
	<p>Approve only if the new browser shows <strong><bdi>{entry.code}</bdi></strong>.
		It will have full access to this Hive.</p>
	<div class="line">
		<button class="primary" disabled={busy} onclick={()=>decide(true)}>Yes</button>
		<button disabled={busy} onclick={()=>decide(false)}>No</button>
	</div>
	{#if failed}<small role="alert">Could not confirm the decision. Check the connection and try again.</small>{/if}
</div>
<style>
	.access{padding:12px;border-radius:10px;background:var(--pale);gap:9px;overflow-wrap:anywhere}
	strong{color:var(--ink)}
	button{flex:1}
</style>
