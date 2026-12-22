<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
	import {Clock3,CalendarDays} from '@lucide/svelte'
	import type {Draft} from './drafts.svelte'
	import {zone} from './calendar'
	import Repeat from './Repeat.svelte'
	import './schedule.css'
	const list=[['interval','Interval'],['weekdays','Weekdays'],['monthly','Monthly'],['cron','Custom']] as const
	let {draft}:{draft:Draft}=$props()
</script>
<div class="timing">
	<div class="line">
		<div class="types" role="group" aria-label="First run">
			<button type="button" aria-pressed={!draft.delay} onclick={()=>draft.delay=false}><Clock3 size={15}/>Now</button>
			<button type="button" aria-pressed={draft.delay} onclick={()=>draft.delay=true}><CalendarDays size={15}/>Date &amp; time</button>
		</div>
		{#if draft.delay}
			<label class="start">First run · {zone}
				<input type="datetime-local" required bind:value={draft.start}
					onchange={e=>{if(!draft.at)draft.at=e.currentTarget.value.slice(11,16)}}/>
			</label>
		{/if}
	</div>
	<div class="line">
		<label class="repeat"><input type="checkbox" bind:checked={draft.repeat}/> Repeat</label>
		{#if draft.repeat}
			<div class="types" role="group" aria-label="Repeat pattern">
				{#each list as [key,name]}
					<button type="button" aria-pressed={draft.rule===key} onclick={()=>{draft.rule=key;if(key==='cron'&&!draft.expression)draft.expression='0 * * * *'}}>{name}</button>
				{/each}
			</div>
		{/if}
	</div>
	{#if draft.repeat}<Repeat {draft}/>{/if}
</div>
