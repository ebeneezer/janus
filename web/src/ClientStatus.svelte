<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
	import {amount} from './amounts'
	import Rates from './Rates.svelte'
 import {Activity} from '@lucide/svelte'
	import {onMount} from 'svelte'
	import {request} from './api'
	import {ui} from './state.svelte'
	type Meter={calls:string,errors:string,total_us:string,max_us:string}
	type Report={transfers:import("./rates").Transfers,uptime_ms:number,stages:{http:Meter|null}}
	let data=$state<Report|null>(null)
	let http=$derived(data?.stages.http)
	let loading=false
	async function read() {
		if (loading) return
		loading=true
		try {
			data=await request<Report>('telemetry')
			ui.online=true
		} catch { data=null; ui.online=false }
		finally {loading=false}
	}
	onMount(()=>{
		void read()
		const timer=setInterval(()=>{if(!document.hidden)void read()},5000)
		return ()=>clearInterval(timer)
	})
</script>
<div class="metric">
		<b><Activity size={16}/>Client telemetry</b>
		{#if data}
			<div><small>Uptime</small>{Math.floor(data.uptime_ms/60000)} min</div>
			{#if http}
				<div><small>Requests</small>{http.calls}</div>
				<div><small>Errors</small>{http.errors}</div>
				<div title="Mean time to prepare HTTP response headers"><small>Response</small>{(Number(http.total_us)/Number(http.calls)/1000).toFixed(2)} ms</div>
			{/if}
		<Rates values={data.transfers}/>
		{#if data.transfers?.catalog}
			<span>Catalog · {data.transfers.catalog.files.toLocaleString()} file entries · {amount(data.transfers.catalog.bytes)}</span>
		{/if}
  {:else}<small>No measurements available</small>{/if}
	</div>
