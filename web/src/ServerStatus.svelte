<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
	import {editing} from './editing.svelte'
	import {progress,type Indexer} from './indexing.svelte'
	import Rates from './Rates.svelte'
 let {count}:{count:number}=$props()
	import {ui} from './state.svelte'
	import {tree} from './servers.svelte'
	import {read} from './catalog'
	type Status={indexer?:Indexer,transfers:import('./rates').Transfers,version:string,cpu_percent:number|null}
	let data=$state<Status|null>(null)
	let focus=$derived(editing.current?.server||ui.active||tree.opened)
	$effect(()=>{
		const server=focus
		data=null
		progress.server=server
		progress.info=undefined
		if(!server||!tree.remote)return
		let stopped=false,busy=false
		const stop=new AbortController()
		async function update(){
			if(busy||document.hidden)return
			busy=true
			try{
				const next=await read<Status>({view:'status',server},stop.signal)
				if(!stopped){data=next;progress.info=next.indexer}
			}catch{if(!stopped){data=null;progress.info=undefined}}finally{busy=false}
		}
		void update()
		const timer=setInterval(update,5000)
		return ()=>{stopped=true;clearInterval(timer);stop.abort()}
	})
</script>
{#if focus&&tree.remote}
	<div class="metric servermetric">
		<b>{focus}<span>{count}</span></b>
		<div><small>janusd</small>{data?.version??'—'}</div>
		<div title="CPU utilization on the server host"><small>CPU</small>{data?.cpu_percent==null?'—':data.cpu_percent.toFixed(1)+'%'}</div>
		 {#if data?.indexer}
			<div title="Server configuration · [indexer] in janusd.toml"><small>Indexer</small>{data.indexer.enabled?data.indexer.interval_seconds+' s':'Off'}</div>
		{/if}
		<Rates values={data?.transfers}/>
	</div>
{/if}
