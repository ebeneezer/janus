<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
	import {ask,type Reference} from './browserAccess'
	let {waiting=$bindable(),disabled}:{waiting:boolean,disabled:boolean}=$props()
	let reference=$state<Reference>(),error=$state('')
	async function start(){
		if(disabled||waiting)return
		waiting=true
		error=''
		try{error=await ask(value=>reference=value)}
		finally{reference=undefined;waiting=false}
	}
</script>

<div class="pad stack" aria-live="polite">
	{#if reference}
		<h3>Waiting for approval · <bdi>{reference.code}</bdi></h3>
		<p>Client <strong><bdi>{reference.client}</bdi></strong><br>
			Source IP <bdi>{reference.peer}</bdi></p>
		<p>Open Client settings in a paired browser or the Android app.
			Check that the code matches and choose Yes within two minutes.</p>
	{:else}
		<p>Ask a paired browser or the Janus Android app in this Hive to approve access.</p>
		<button class="primary" type="button" disabled={disabled||waiting} onclick={start}>
			{waiting?'Requesting…':'Request access'}
		</button>
		{#if error}<small role="alert">{error}</small>{/if}
	{/if}
</div>
<style>
	div{overflow-wrap:anywhere;border-bottom:1px solid var(--line)}
	bdi{color:var(--ink)}
	h3 bdi{color:var(--accent)}
</style>
