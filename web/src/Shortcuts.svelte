<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
	import {range} from './cron'
	let {field,on,set,precise=$bindable()}:{field:number,on:number[],set:(ns:number[])=>void,precise:boolean}=$props()
	const match=(ns:number[])=>ns.length===on.length&&ns.every(n=>on.includes(n))
	const presets=[5,10,15,30].map(step=>({step,ns:range(0).filter(n=>!(n%step))}))
</script>
<div class="line shortcuts">
	<button type="button" aria-pressed={!on.length} onclick={()=>set([])}>Any</button>
	{#if field===0}
		{#each presets as {step,ns}}
			<button type="button" aria-pressed={match(ns)} onclick={()=>set([...ns])}>Every {step} min</button>
		{/each}
		<button type="button" aria-expanded={precise} onclick={()=>precise=!precise}>
			{precise?'Hide minutes':'Pick minutes'}
		</button>
	{:else if field===4}
		<button type="button" aria-pressed={match([1,2,3,4,5])} onclick={()=>set([1,2,3,4,5])}>Mon – Fri</button>
		<button type="button" aria-pressed={match([6,0])} onclick={()=>set([6,0])}>Weekend</button>
	{/if}
</div>
