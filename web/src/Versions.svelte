<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
	import {onMount} from 'svelte'
	import {read,when,type Entry,type Context,type Version,type Page} from './catalog'
	let {ctx,item,filter,choose,current}:{ctx:Context,item:Entry,filter:string,
		choose:(v:Version)=>void,current?:import('./tasks').Pin}=$props()
	let rows=$state<Version[]>([])
	let busy=$state(false),more=$state(false),failed=$state(false)
	const stop=new AbortController()
	async function load(){
		busy=true;failed=false
		try{
			const page=await read<Page<Version>>({...ctx,view:'history',file:item.file,filter:ctx.criteria?'':filter,offset:rows.length},stop.signal)
			rows.push(...page.items);more=page.more
		}catch{failed=true}finally{busy=false}
	}
	onMount(()=>{void load();return ()=>stop.abort()})
</script>
<div class="subtree versions">
	{#each rows as v (v.archive+':'+v.ordinal)}
		<button class="row" aria-pressed={current?.archive===v.archive&&current?.ordinal===v.ordinal}
			title={v.name} onclick={()=>choose(v)}>
			<span class="crop"><time datetime={v.started}>{when(v)}</time>
				<small>{v.name}</small><small>{v.mode} · {v.user??v.uid} · {v.group??v.gid}
				{v.size!==null?' · '+Number(v.size).toLocaleString()+' B':''}</small>
			</span>
			{#if filter&&v.matched}<small>Match</small>{/if}
		</button>
	{/each}
	{#if busy}<small class="note">Loading generations…</small>
	{:else if failed||more}<button class="plain" onclick={load}>{failed?'Retry':'More generations'}</button>{/if}
</div>
