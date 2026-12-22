<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
	import type {Draft} from './drafts.svelte'
	import {example} from './cron'
	let {draft,valid}:{draft:Draft,valid:boolean}=$props()
	let open=$state(false)
	$effect(()=>{if(!valid)open=true})
</script>
<details bind:open>
	<summary>Cron expression</summary>
	<label>Minute · Hour · Day of month · Month · Weekday
		<input required maxlength="512" bind:value={draft.expression} placeholder={example}
			aria-label="Cron expression" aria-invalid={!valid} spellcheck="false" autocomplete="off"/>
	</label>
	{#if !valid}<small>Use five fields with numbers, ranges, lists, * or steps.</small>{/if}
</details>
<style>
	input{font:15px ui-monospace,monospace;letter-spacing:.09em}
</style>
