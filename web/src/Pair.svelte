<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
	import {onMount} from 'svelte'
	import RequestAccess from './RequestAccess.svelte'
	import Setup from './Setup.svelte'
	import type {Offer} from './setup'
	let {offer}:{offer?:Offer}=$props()
	let failed=$state(false)
	onMount(()=>{
		if(!offer?.first)return
		if(!offer.connect){failed=true;return}
		const cancel=new AbortController()
		offer.connect(cancel.signal).catch(()=>0).then(status=>{
			if(cancel.signal.aborted)return
			if(status===204)location.reload()
			else failed=true
		})
		return ()=>cancel.abort()
	})
</script>

<main>
	<section>
		<h2>
			<img src="/assets/janus-app-icon-256.png" alt="" width="36" height="36">
			{offer?.recovery?'Recover browser access':offer?.first?'First browser':offer?'Set up Janus':'Pair this browser'}
		</h2>
		{#if offer?.first}
			<div class="pad stack">
				{#if failed}
					<p role="alert">This private page could not connect your browser. If it expired or was replaced, get a new page from the installer.</p>
					<a href="/">Open Janus</a>
				{:else}
					<p role="status">Opening Janus…</p>
				{/if}
			</div>
		{:else if offer}
			<Setup {offer}/>
		{:else}
			<RequestAccess/>
		{/if}
	</section>
</main>
<style>
	main{max-width:440px;padding:18px;justify-content:center;overflow-wrap:anywhere}
	h2{min-height:60px;font-size:16px}
</style>
