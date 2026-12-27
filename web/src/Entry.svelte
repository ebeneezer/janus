<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
	import {onDestroy} from 'svelte'
	import Join from './Join.svelte'
	import Pair from './Pair.svelte'

	async function identify(signal:AbortSignal){
		const response=await fetch('/api/client/join/ready',{
			method:'POST',mode:'same-origin',redirect:'error',cache:'no-store',
			signal:AbortSignal.any([signal,AbortSignal.timeout(6000)])
		})
		if(response.status===409)return true
		if(response.status===204)return false
		throw Error()
	}

	const cancel=new AbortController()
	const member=identify(cancel.signal)
	onDestroy(()=>cancel.abort())
</script>

{#await member}
	<p role="status">Opening Janus…</p>
{:then enrolled}
	{#if enrolled}<Pair/>{:else}<Join/>{/if}
{:catch}
	<main class="join">
		<section class="pad stack">
			<p role="alert">Could not check this client's Hive membership.</p>
			<button onclick={()=>location.reload()}>Try again</button>
		</section>
	</main>
{/await}
