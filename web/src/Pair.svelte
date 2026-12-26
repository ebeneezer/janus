<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
	import RequestAccess from './RequestAccess.svelte'
	import Setup from './Setup.svelte'
	import type {Offer} from './setup'
	let {offer}:{offer?:Offer}=$props()
</script>

<main>
	<section>
		<h2>
			<img src="/assets/janus-app-icon-256.png" alt="" width="36" height="36">
			{offer?.recovery?'Recover browser access':offer?'Set up Janus':'Pair this browser'}
		</h2>
		{#if offer}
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
