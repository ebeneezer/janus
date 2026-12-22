<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
	import type {Context} from './catalog'
	import Branch from './Branch.svelte'
	import Filter from './Filter.svelte'
	import './browser.css'
	import './criteria.css'
	let {ctx}:{ctx:Context}=$props()
	let criteria=$state<object|null>(null)
	let filter=$state('')
</script>
<div class="browser">
	<Filter {ctx} bind:filter bind:criteria/>
	<div hidden={!!filter} class="treeview"><Branch {ctx}/></div>
	{#if filter}
		{#key filter}<div class="treeview results"><Branch ctx={{...ctx,criteria}} {filter}/></div>{/key}
	{/if}
</div>
