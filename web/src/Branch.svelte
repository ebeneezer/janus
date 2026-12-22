<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
	import {onMount} from 'svelte'
	import {read,type Context,type Entry,type Page} from './catalog'
	import Leaf from './Leaf.svelte'
	let {ctx,parent,filter=''}:{ctx:Context,parent?:Entry,filter?:string}=$props()
	let items=$state<Entry[]>([])
	let busy=$state(false),more=$state(false),error=$state('')
	const abort=new AbortController()
	async function load(){
		busy=true;error=''
		try {
			const data=await read<Page<Entry>>({...ctx,view:filter?'search':'directory',
				path:parent?.path||'',origin:parent?.origin||0,offset:items.length,filter:ctx.criteria?'':filter},abort.signal)
			if(abort.signal.aborted)return
			if(!ctx.generation)ctx.generation=data.generation
			items.push(...data.items)
			more=data.more
		}catch{error='Catalog unavailable. Please retry.'}
		finally{busy=false}
	}
	onMount(()=>{void load();return ()=>abort.abort()})
</script>
<div class={{subtree:!!parent}}>
	{#each items as item ([item.origin,item.path].join(':'))}
		<Leaf {ctx} {item} {filter}/>
	{/each}
	{#if busy}<small class="note" role="status">{filter?'Searching file metadata…':'Loading…'}</small>
	{:else if error}<button class="plain" onclick={load}>{error}</button>
	{:else if more}<button class="plain" onclick={load}>Load more</button>
	{:else if !items.length}<small class="note">{filter?'No matches':'Empty directory'}</small>{/if}
</div>
