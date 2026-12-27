<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
	import type {Interfaces} from './interfaces.svelte'
	let {p}:{p:Interfaces}=$props()
	let rows=$derived(p.current!.interfaces)
	let missing=$derived(p.current!.selected?.filter(n=>!rows.some(i=>i.name===n))??[])
	let choices=$derived([...rows,...missing.map(name=>({name,addresses:['Unavailable']}))]
		.map(row=>({...row,checked:p.draft?.includes(row.name)??false})))
</script>

<div class="picker">
	<div class="localrows">
		<label class="localrow">
			<input type="checkbox" checked={p.draft===null} disabled={p.busy}
				onchange={e=>p.draft=e.currentTarget.checked?null:[]}/>
			All interfaces
		</label>
		{#each choices as {name,addresses,checked}}
			<label class="localrow">
				<input type="checkbox" {checked} disabled={p.busy||missing.includes(name)&&!checked}
					onchange={()=>p.toggle(name)}/>
				<span>{name}{#if addresses.length}<small>{addresses.join(', ')}</small>{/if}</span>
			</label>
		{/each}
	</div>
	{#if !p.draft?.length&&p.draft!==null}<small>Select at least one interface.</small>{/if}
	{#if p.current?.tailscale}<p>Apply replaces the current Tailscale restriction.</p>{/if}
	<p>HTTP is unencrypted. Use only local or trusted private interfaces. Changing interfaces may disconnect this browser.</p>
	<div class="line actions">
		<span class="spacer"></span>
		<button disabled={p.busy} onclick={()=>p.close()}>Cancel</button>
		<button class="primary" disabled={!p.valid} onclick={()=>p.update(true)}>
			{p.busy?'Applying…':'Apply'}
		</button>
	</div>
</div>
<style>
	label.localrow{gap:9px;padding:8px}
	small{margin:0}
</style>
