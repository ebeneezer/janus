<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
	import {labels} from './calendar'
	import type {Draft} from './drafts.svelte'
	let {draft}:{draft:Draft}=$props()
	let weekly=$derived(draft.rule==='weekdays')
	let field=$derived(weekly?'week' as const:'dates' as const)
	let on=$derived(draft[field])
	function pick(day:number){
		draft[field]=on.includes(day)?on.filter(n=>n!==day):[...on,day]
	}
</script>
<div class={["calendar",{weekly}]}>
	<div class="days" role="group" aria-label={weekly?'Weekdays':'Days of month'}>
		{#each Array(weekly?7:31) as _,i}
			<button type="button" onclick={()=>pick(i+1)} aria-pressed={on.includes(i+1)}>
				{weekly?labels[i]:i+1}
			</button>
		{/each}
	</div>
	<div class="clock">
		{#if !weekly}
			<label>Every
				<input aria-label="Months between runs" type="number" min="1" max="1200" required bind:value={draft.months}/>
				{draft.months===1?'month':'months'}
			</label>
		{/if}
		<label>At <input type="time" required bind:value={draft.at}/></label>
		<small>{draft.zone}</small>
	</div>
</div>
{#if !weekly&&on.some(n=>n>28)}<small>Months without a selected day skip that occurrence.</small>{/if}
