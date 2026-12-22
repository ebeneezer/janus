<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
	import type {Draft} from './drafts.svelte'
	let {draft}:{draft:Draft}=$props()
	const zone=Intl.DateTimeFormat().resolvedOptions().timeZone
</script>
<div class="timing">
	<label>Start
		<select bind:value={draft.delay}>
			<option value={false}>Immediately</option>
			<option value={true}>At a specific time</option>
		</select>
	</label>
	{#if draft.delay}
		<label>Start time · {zone}<input type="datetime-local" required bind:value={draft.start}/></label>
	{/if}
	<label>Frequency
		<select bind:value={draft.repeat}>
			<option value={false}>Once</option>
			<option value={true}>Repeat</option>
		</select>
	</label>
	{#if draft.repeat}
		<div class="interval">
			<label>Every<input type="number" required min="1" step="1" max="9999" bind:value={draft.every}/></label>
			<label>Unit
				<select bind:value={draft.unit}>
					{#each [[1,'Minutes'],[60,'Hours'],[1440,'Days'],[10080,'Weeks']] as [n,title]}
						<option value={n}>{title}</option>
					{/each}
				</select>
			</label>
		</div>
	{/if}
</div>
<style>
	.timing,.interval{display:grid;gap:12px;grid-template-columns:repeat(auto-fit,minmax(min(100%,210px),1fr))}
	.interval{grid-template-columns:1fr 1.45fr}
	label{min-width:0}
</style>
