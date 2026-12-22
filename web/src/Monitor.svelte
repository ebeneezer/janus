<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
	import {Activity,ListChecks} from '@lucide/svelte'
	import {onMount} from 'svelte'
	import {request} from './api'
	import {ui} from './state.svelte'
	type Meter={calls:string,errors:string,total_us:string,max_us:string}
	type Report={uptime_ms:number,stages:{http:Meter|null}}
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
<footer>
	<div class="task"><b><ListChecks size={17}/>Tasks</b><small>Task runner unavailable</small></div>
	<div class="metric">
		<b><Activity size={17}/>Client telemetry</b>
		{#if data}
			<div><small>Uptime</small>{Math.floor(data.uptime_ms/60000)} min</div>
			{#if http}
				<div><small>Requests</small>{http.calls}</div>
				<div><small>Errors</small>{http.errors}</div>
				<div title="Mean time to prepare HTTP response headers"><small>Mean response</small>{(Number(http.total_us)/Number(http.calls)/1000).toFixed(2)} ms</div>
			{/if}
		{:else}<small>No measurements available</small>{/if}
	</div>
</footer>
