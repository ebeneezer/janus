<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
	import {onDestroy} from 'svelte'
	import type {Offer} from './setup'
	const cancel=new AbortController()
	onDestroy(()=>cancel.abort())
	let {offer}:{offer:Offer}=$props()
	const kind=$derived(offer.recovery?'recovery':'setup')
	let busy=$state(false),status=$state(0)
	const messages:Record<number,string>={
		401:'This recovery link is invalid or has expired. Request a new recovery link.',
		409:'This client is already in a Hive. Open Janus to request browser access.',
		410:'This setup link is invalid or has expired. Request a new link from the installer.',
		503:'Cannot reach the Hive. Check the connection and try again.'
	}
	async function connect(){
		if(!offer.connect||busy)return
		busy=true
		try{
			status=await offer.connect(cancel.signal)
			if(cancel.signal.aborted)return
			if(status===204){location.reload();return}
		}catch{status=-1}
		busy=false
	}
</script>
<div class="pad stack">
	<p>Janus client<br><strong><bdi>{location.host}</bdi></strong></p>
	{#if !offer.connect}
		<p role="alert">Open the complete HTTPS {kind} link from the installer.</p>
	{:else}
		{#if status&&status!==204}
			<p role="alert">{messages[status]??'Could not confirm access. Open Janus to check access.'}</p>
		{/if}
		{#if !status||status===503||status===204}
			<p>Only continue if you requested this {kind} link and recognize the client.
				This browser will have full access to the Hive.</p>
			<button class="primary" disabled={busy} onclick={connect}>
				{busy?'Connecting…':'Connect this browser'}
			</button>
		{:else}
			<button onclick={()=>location.reload()}>Open Janus</button>
		{/if}
	{/if}
</div>
<style>
	strong{font-size:16px;color:var(--ink)}
</style>
