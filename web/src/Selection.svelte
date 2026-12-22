<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
	import {X} from '@lucide/svelte'
	import {ui} from './state.svelte'
	import {marks} from './catalog'
	import {summary} from './summary'
	let {keys,count}:{keys:string[],count:number}=$props()
	let total=$derived(summary(keys.map(k=>marks.get(k)!)))
	const fmt=new Intl.NumberFormat(undefined,{maximumFractionDigits:2})
	let mb=$derived(total.bytes>0n&&total.bytes<10000n?'<0.01':fmt.format(Number(total.bytes)/1000000))
</script>
<div class="selection">
	<span>{keys.length} selected</span>
	{#if count>1}<span>{count} repositories</span>{/if}
	<span>{total.files.toLocaleString()} {total.files===1?'file':'files'}</span>
	<span>{total.folders.toLocaleString()} {total.folders===1?'folder':'folders'}</span>
	<span title={total.bytes.toLocaleString()+' bytes'}>{mb} MB</span>
	<button disabled={ui.busy} class="plain" aria-label="Clear selection across all repositories" title="Clear selection across all repositories"
		onclick={()=>keys.forEach(k=>marks.delete(k))}><X size={14}/></button>
</div>
<style>
	.selection{display:flex;align-items:center;gap:4px 12px;justify-content:flex-end;flex-wrap:wrap;font-size:12px;
		font-weight:500;color:var(--muted);font-variant-numeric:tabular-nums;padding:6px 0}
	span{white-space:nowrap}
	span:first-child,.selection span:last-of-type{color:var(--accent);font-weight:650}
	.selection button{padding:4px}
</style>
