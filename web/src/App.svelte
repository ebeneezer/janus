<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
	import {transitionMs} from './motion'
	import {observe} from './discovery'
	import {onMount} from 'svelte'
	import {ui,refresh} from './state.svelte'
	import {layout} from './layout.svelte'
	import Pane from './Pane.svelte'
 import {folded,reserve} from './panes.svelte'
 import Toolbar from './Toolbar.svelte'
	import Forest from './Forest.svelte'
	import Workspace from './Workspace.svelte'
	import Settings from './Settings.svelte'
	import {tree} from './servers.svelte'
	import {sync} from "./draftSync"
	import Details from './Details.svelte'
	import Split from './Split.svelte'
	import Monitor from './Monitor.svelte'
 import AndroidUpdate from './AndroidUpdate.svelte'
	const serversTitle='Servers'
	onMount(()=>{void refresh();return observe()})
	$effect(()=>{for(const host of tree.all)sync(host.name)})
	$effect(()=>{document.documentElement.dataset.theme=layout.theme})
</script>

<main style:--transition-time={transitionMs+'ms'}>
	<Toolbar/>
 {#if ui.client?.android}<AndroidUpdate automatic/>{/if}
	{#if ui.settings}<Settings/>{/if}
	{#if ui.error}<div role="alert">{ui.error}</div>{/if}
	<div class="desk"
  style:--l={folded("left")?"54px":folded("mid")&&folded("right")?"minmax(0,1fr)":"min("+layout.left+"px,calc(100% - "+reserve()+"px))"}
  style:--m={folded('mid')?'54px':folded('right')?'minmax(0,1fr)':'min('+layout.mid+'px,35%,calc(100% - var(--l) - 290px))'}
  style:--r={folded('right')?'54px':'minmax(0,1fr)'}>
  <Pane name={serversTitle} field="left"><Forest title={serversTitle}/></Pane>
  {#if !ui.client?.mobile||tree.all.length}<Split field="left"/>
  <Pane name="Repositories" field="mid"><Workspace/></Pane>
  <Split field="mid"/>
  <Pane name={ui.client?.mobile?"Catalog":tree.remote?'Task Definition':'Configuration'} field="right"><Details/></Pane>{/if}
 </div>
 {#if ui.client&&!ui.client.mobile}<Monitor/>{/if}
</main>
