<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
	import {onMount} from 'svelte'
	import {ui,refresh} from './state.svelte'
	import {layout,loadLayout} from './layout.svelte'
	import Toolbar from './Toolbar.svelte'
	import Forest from './Forest.svelte'
	import Workspace from './Workspace.svelte'
	import Details from './Details.svelte'
	import Split from './Split.svelte'
	import Monitor from './Monitor.svelte'
	onMount(()=>{void refresh(); void loadLayout()})
	$effect(()=>{document.documentElement.dataset.theme=layout.theme})
</script>

<main>
	<Toolbar/>
	{#if ui.error}<div role="alert">{ui.error}</div>{/if}
	<div class={["desk",{compact:!!ui.active}]}
		style:--left={layout.left+'px'} style:--mid={layout.mid+'px'}>
		<Forest/>
		<Split field="left"/>
		<Workspace/>
		<Split field="mid"/>
		<Details/>
	</div>
	<Monitor/>
</main>
