<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
	import {onDestroy} from 'svelte'
	import {ask,type Reference} from './browserAccess'
	const cancel=new AbortController()
	onDestroy(()=>cancel.abort())
	let waiting=$state(false)
	let reference=$state<Reference>(),error=$state('')
	async function start(){
		if(waiting)return
		waiting=true
		error=''
		try{error=await ask(cancel.signal,value=>reference=value)}
		finally{reference=undefined;waiting=false}
	}
</script>

<div class="pad stack" aria-live="polite">
	{#if reference}
		<h3>Waiting for approval · <bdi>{reference.code}</bdi></h3>
		<p>Client <strong><bdi>{reference.client}</bdi></strong><br>
			Source IP <bdi>{reference.peer}</bdi></p>
		<p>On a device with access to this Hive, open Client settings.
			Check that the code matches and choose Yes within two minutes.</p>
	{:else}
		<p>First browser? Open the private page from the installer. Janus opens automatically once the certificate is trusted.</p>
		<p>Additional browser? Request approval from a device with access to this Hive.</p>
		<button class="primary" type="button" disabled={waiting} onclick={start}>
			{waiting?'Requesting…':'Request access'}
		</button>
		{#if error}<small role="alert">{error}</small>{/if}
	{/if}
	<p>No trusted device available? Open the private recovery link from the enrolled client’s administration session.</p>
</div>
<style>
	bdi{color:var(--ink)}
	h3 bdi{color:var(--accent)}
</style>
