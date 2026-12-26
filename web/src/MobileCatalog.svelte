<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
	import {untrack} from 'svelte'
	import {ui} from './state.svelte'
	import Browser from './Browser.svelte'
	import Selection from './Selection.svelte'
	import {keysFor,countRepos} from './drafts.svelte'
	let {server,repo}:{server:string,repo:string}=$props()
	let ctx=$state(untrack(()=>({server,repo,generation:''})))
	let keys=$derived(keysFor(server))
</script>
<h2 class="definition">Catalog <span class="crop">{repo}</span>
	{#if keys.length}<Selection {keys} count={countRepos(keys)}/>{/if}
</h2>
<Browser {ctx}/>
<p class="pad">{ui.client?.host} preview · Browse and select versions. File transfers are not available yet.</p>
