<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
	import type {Draft} from './drafts.svelte'
	import {calendar,describe} from './calendar'
	import DayPicker from './DayPicker.svelte'
	import Cron from './Cron.svelte'
	let {draft}:{draft:Draft}=$props()
	let hint=$derived.by(()=>{
		try{const c=calendar(draft);return c?describe(c):''}
		catch{return ''}
	})
</script>
<div class="repeat-plan">
	{#if draft.rule==='interval'}
		<div class="line cadence">
			<label>Every<input type="number" required min="1" step="1" max="9999" bind:value={draft.every}/></label>
			<select aria-label="Unit" bind:value={draft.unit}>
				{#each [[1,'Minutes'],[60,'Hours'],[1440,'Days'],[10080,'Weeks']] as [n,title]}
					<option value={n}>{title}</option>
				{/each}
			</select>
		</div>
	{:else if draft.rule==='cron'}
		<Cron {draft}/>
	{:else}
		<DayPicker {draft}/>
	{/if}
	{#if hint}<small class="recap" aria-live="polite">Then · {hint}</small>{/if}
</div>
