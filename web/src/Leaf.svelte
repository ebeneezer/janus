<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
	import {read,branches,markKey,when,type Page,type Entry,type Context,type Version} from './catalog'
	import {selection} from './editSelection'
	const marks=selection()
	import Branch from './Branch.svelte'
	import Versions from './Versions.svelte'
	import Name from './Name.svelte'
	let {ctx,item,filter}:{ctx:Context,item:Entry,filter:string}=$props()
	let key=$derived(markKey(ctx,item))
	let chosen=$derived(marks.get(key))
	let expanded=$state(false)
	let open=$derived(filter?expanded:branches.has(key))
	let history=$state(false),busy=$state(false)
	function choose(version?:Version){
		marks.set(key,{entry:item,version})
		history=false
	}
	async function toggle(){
		if(chosen){marks.delete(key);history=false}
		else if(item.leaf&&filter){
   busy=true
   try{
    const page=await read<Page<Version>>({...ctx,view:'history',file:item.file,filter:ctx.criteria?'':filter})
    if(page.items[0])choose(page.items[0])
   }catch{history=true}finally{busy=false}
  }else choose()
	}
	function click(){
		if(item.folder){
			if(filter)expanded=!expanded
			else if(open)branches.delete(key)
			else branches.add(key)
		}
		else if(item.count>1)history=!history
		else toggle()
	}
</script>
<div class={["entry",{picked:!!chosen}]}>
	<label class="mark"><input type="checkbox" aria-label={'Select '+item.label} disabled={busy} checked={!!chosen} onchange={toggle}/></label>
	<button class="row" title={item.path||item.label} aria-expanded={item.folder?open:item.count>1?history:undefined} onclick={click}>
		<Name {item} {open} {filter}/>
		{#if chosen?.version}<small class="stamp">{when(chosen.version)}</small>{/if}
	</button>
	{#if item.leaf&&item.folder}
		<button class="plain" onclick={()=>history=!history}>History</button>
	{/if}
</div>
{#if history}
	<Versions {ctx} {item} {filter} {choose} current={chosen?.version}/>
{/if}
{#if open}<Branch ctx={{...ctx,criteria:null}} parent={item}/>{/if}
