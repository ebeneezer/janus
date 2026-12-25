<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
	import {Folder,File,ChevronRight} from '@lucide/svelte'
	import type {Picker} from './picker.svelte'
	let {p}:{p:Picker}=$props()
	let page=$derived(p.page)
</script>
{#if p.error}
	<small role="alert">Cannot open this folder. Check permissions or choose another location.</small>
{:else if page}
	{#key page}
		<div class="localrows">
			{#each p.rows as {row,path,checked}}
				<div class={['localrow',{checked}]}>
					{#if p.backup}
						<label class="mark"><input type="checkbox" disabled={!row.available&&!checked} {checked}
							aria-label={'Select '+path} onchange={()=>p.toggle(path)}/></label>
					{/if}
					<button type="button" class="row" title={path} disabled={!row.available}
						onclick={()=>row.file?p.toggle(path):p.open(path)}>
						{#if row.file}<File size={16}/>{:else}<Folder size={16}/>{/if}
						<span>{row.name}</span>
						{#if !row.available}<small>Unavailable</small>
						{:else if !row.file}<ChevronRight size={15}/>{/if}
					</button>
				</div>
			{:else}
				<small>{p.filter?'No matches':!p.path?'No locations configured':p.backup?'No entries':'No subfolders'}</small>
			{/each}
		</div>
	{/key}
	{#if page.next||p.previous.length}
		<div class="line">
			<button type="button" disabled={!p.previous.length} onclick={()=>p.previous.pop()}>Previous</button>
			<small>Page {p.previous.length+1}</small>
			<button type="button" disabled={!page.next} onclick={()=>p.next()}>Next</button>
		</div>
	{/if}
	{#if page.skipped}<small>{page.skipped} unsupported entries hidden</small>{/if}
{:else}
	<small role="status">Loading…</small>
{/if}
