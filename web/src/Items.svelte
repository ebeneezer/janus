<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
	import {X} from '@lucide/svelte'
	import type {Action} from './tasks'
	let {items,remove}:{remove?:(i:number)=>void,items:Extract<Action,{kind:'restore'}>['items']}=$props()
</script>
<div class="chosen">
	{#each items as item,i}
		<div>
			<b>{item.repo}</b>
			<span title={item.path}>{item.path||'/'}{item.folder&&item.path?'/':''}</span>
			<small>{item.version?new Date(item.version.started).toLocaleString():'Snapshot '+item.generation}</small>
			{#if remove}<button type="button" class="icon plain" aria-label={'Remove '+item.repo+' / '+item.path} title="Remove from selection" onclick={()=>remove?.(i)}><X size={14}/></button>{/if}
		</div>
	{/each}
</div>
<style>
	.chosen{overflow:auto;max-height:25vh}
	.chosen div{display:flex;gap:5px 12px;align-items:baseline;flex-wrap:wrap;
		padding:7px 0;border-bottom:1px solid var(--line);font-size:13px;overflow-wrap:anywhere}
	span{flex:1 1 140px;white-space:pre-wrap}
	b{color:var(--accent)}
</style>
