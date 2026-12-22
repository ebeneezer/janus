<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
	import {Folder,FolderOpen,File,ChevronRight,ChevronDown,Layers} from '@lucide/svelte'
	import {timestamp,files,amount} from './amounts'
 import type {Entry} from './catalog'
	let {item,open,filter}:{item:Entry,open:boolean,filter:string}=$props()
</script>
{#if item.folder}
	{#if open}<ChevronDown size={12}/><FolderOpen size={16}/>
	{:else}<ChevronRight size={12}/><Folder size={16}/>{/if}
{:else}
	<span class="indent"></span><File size={15}/>
{/if}
<span class="crop">{item.label}
	{#if item.folder}
  <small title="Subtree totals and latest change">{files(item.files)} · {amount(item.bytes)}{#if item.latest_ns} · {timestamp(new Date(Number(item.latest_ns)/1e6))}{/if}</small>
 {/if}
 {#if filter}<small>{item.path}</small>{/if}
</span>
{#if item.leaf&&item.count>1}
	<span class="stackmark" title={item.count+' generations'} aria-label={item.count+' generations'}>
		<Layers size={13}/>{item.count}
	</span>
{/if}
