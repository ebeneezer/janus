<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
	import {onMount} from 'svelte'
	import {read,type Page,type Context} from './catalog'
	type Archive={id:string,name:string,started:string}
	let {ctx}:{ctx:Context}=$props()
	let rows=$state<Archive[]>([])
	let loading=$state(true),failed=$state(false)
	const stop=new AbortController()
	async function load(){
		loading=true;failed=false
		try{
			for(;;){
				const page=await read<Page<Archive>>({...ctx,view:'archives',offset:rows.length},stop.signal)
				rows.push(...page.items)
				if(!page.more)break
			}
		}catch{failed=true}finally{loading=false}
	}
	onMount(()=>{void load();return ()=>stop.abort()})
</script>
<label>Archive
	<select name="archive" disabled={loading}>
		<option value="">{loading?'Loading archives…':'All archives'}</option>
		{#each rows as row}
			<option value={row.id}>{new Date(row.started).toLocaleString()} · {row.name}</option>
		{/each}
	</select>
</label>
{#if failed}<button type="button" onclick={load}>Retry archive list</button>{/if}
