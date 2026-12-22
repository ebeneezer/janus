<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
	import {RefreshCw,Settings} from '@lucide/svelte'

 import ClientCard from './ClientCard.svelte'
	import {ui,refresh,select} from './state.svelte'
</script>
<header class="toolbar">
	<button class="plain brand" onclick={()=>select('')} disabled={ui.busy}>
		<img src="/assets/janus-app-icon-256.png" alt="" width="32" height="32"/>janus
	</button>
	<span class="release" title="Client version">{ui.client?.version??'—'}</span>
	<span class="spacer"></span>
	<ClientCard/>
	<button class="icon" aria-label="Refresh repositories" title="Refresh" disabled={ui.busy || ui.loading}
		onclick={()=>refresh()}><RefreshCw size={16}/></button>
	<button class="icon" aria-label="Settings" title="Settings" aria-pressed={ui.settings}
		disabled={ui.busy} onclick={()=>{ui.settings=!ui.settings}}>
		<Settings size={17}/>
	</button>
</header>
