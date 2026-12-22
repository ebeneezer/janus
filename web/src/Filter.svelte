<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
	import {Search,SlidersHorizontal,X} from '@lucide/svelte'
	import Fields from './Criteria.svelte'
	import type {Context} from './catalog'
	let {ctx,filter=$bindable(),criteria=$bindable()}:{ctx:Context,filter:string,criteria:object|null}=$props()
	let input=$state(''),expanded=$state(false),epoch=$state(0)
	function clear(){criteria=null;input=filter='';epoch++}
	function apply(value:object){
		criteria=value
		input=''
		filter=JSON.stringify(value)
		expanded=false
	}
</script>
<form class="filterbar" onsubmit={e=>{e.preventDefault();criteria=null;filter=input.trim();expanded=false}}>
	<input type="search" aria-label="Filter metadata" placeholder={criteria?'Field filters active':'Filter all file metadata…'} maxlength="64"
		bind:value={input} oninput={e=>{if(!e.currentTarget.value)clear()}} onkeydown={e=>{if(e.key==='Escape')clear()}}/>
	{#if filter||input}<button type="button" aria-label="Clear filter" title="Clear filter" onclick={clear}><X size={15}/></button>{/if}
	<button type="button" aria-expanded={expanded} aria-pressed={!!criteria} onclick={()=>expanded=!expanded} disabled={!ctx.generation}>
		<SlidersHorizontal size={16}/>Filters
	</button>
	<button class="icon" aria-label="Apply filter" disabled={!ctx.generation}><Search size={16}/></button>
</form>
{#if ctx.generation}
	{#key epoch}<div hidden={!expanded}><Fields {ctx} {apply} {clear}/></div>{/key}
{/if}
