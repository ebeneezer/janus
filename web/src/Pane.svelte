<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
	import {PanelLeftClose,PanelLeftOpen,PanelRightClose,PanelRightOpen} from '@lucide/svelte'
	import type {Snippet} from 'svelte'
	import {folded,panes,empty} from './panes.svelte'
	let {name,field,children}:{name:string,field:keyof typeof panes,children:Snippet}=$props()
	let closed=$derived(folded(field))
	let hint=$derived(empty(field)?name+' · No selection':(closed?'Restore ':'Minimize ')+name)
	let Icon=$derived(field==='right'?(closed?PanelRightOpen:PanelRightClose):(closed?PanelLeftOpen:PanelLeftClose))
</script>
<div class={['pane',{closed}]}>
	<button class="fold icon" disabled={empty(field)} aria-expanded={!closed} aria-label={hint} title={hint} onclick={()=>panes[field]=!closed}>
		<Icon size={16}/>
	</button>
	{#if closed}<span class="rail">{name}</span>{/if}
	{@render children()}
</div>
