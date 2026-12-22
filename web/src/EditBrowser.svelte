<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
	import {untrack} from 'svelte'
	import type {Edit} from './editing.svelte'
	import Browser from './Browser.svelte'
	let {edit}:{edit:Edit}=$props()
	const ctx=$state(untrack(()=>({
		server:edit.server,repo:edit.repo,generation:edit.entries(edit.repo)[0]?.generation??''
	})))
</script>
<Browser {ctx}/>
