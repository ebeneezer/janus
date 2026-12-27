<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
 import Added from './Added.svelte'
	import {RefreshCw,Settings} from '@lucide/svelte'
	import ClientCard from './ClientCard.svelte'
	import JanusActivity from './assets/JanusActivity.svelte'
	import {ui,refresh,select} from './state.svelte'
	import {bar,focus} from './taskbar.svelte'
	import {activity} from './runs.svelte'

	const pending=$derived(ui.browsers.length>0)
	const label=$derived(pending?'Client settings · Browser access request':'Settings')
	let busy=$derived(!activity.offline&&!bar.error&&bar.items.some(row=>{
		if(row.server!==focus()||row.disabled||row.run?.state!=='running')return false
		const live=activity.rows[row.server+':'+row.id]
		return live&&!live.stopping&&!live.waiting_for_repo
	}))
</script>
<header class="toolbar">
	<button class="plain brand" onclick={()=>select('')} disabled={ui.busy}>
		<span class="signet">
			{#if busy}<JanusActivity/>{:else}<img src="/assets/janus-app-icon-256.png" alt=""/>{/if}
		</span>janus
	</button>
	<span class="release" title="Client version">{ui.client?.version??'—'}</span>
	<span class="spacer"></span>
	<ClientCard/>
	<button class="icon" aria-label="Refresh repositories" title="Refresh" disabled={ui.busy || ui.loading}
		onclick={()=>refresh()}><RefreshCw size={16}/></button>
	<button class={["icon",{pending}]} aria-label={label} title={label} aria-pressed={ui.settings}
		disabled={ui.busy} onclick={()=>{ui.settings=!ui.settings}}>
		<Settings size={17}/>
	</button>
</header>
<Added/>
<style>
	.signet{display:block;width:56px;height:56px;margin:-9px -5px -9px -6px;flex:none}
	.signet img{display:block;width:100%;height:100%}
	@media(max-width:400px){.signet{width:48px;height:48px;margin-block:-6px}}
</style>
