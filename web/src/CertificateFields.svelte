<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
	import {modes,type Mode} from './certificates'
	import type {Certificates} from './certificates.svelte'
	import AcmeFields from './AcmeFields.svelte'
	let {cert}:{cert:Certificates}=$props()
	let d=$derived(cert.draft)
</script>
<label>Certificate source
	<select value={d.mode} onchange={event=>cert.select(event.currentTarget.value as Mode)}>
		{#each Object.entries(modes) as [mode,name]}
			<option value={mode}>{name}</option>
		{/each}
	</select>
</label>
{#if d.mode!=='automatic'&&d.mode!=='hive'&&d.mode!=='tailscale'}
	<label>Hostname
		<input required bind:value={d.host} placeholder="janus.example.org" spellcheck="false"/>
	</label>
	{#if d.mode==='existing'}
		<label>Full certificate chain path
			<input required bind:value={d.fullchain} placeholder="/path/to/fullchain.pem" spellcheck="false"/>
		</label>
		<label>Private key path
			<input required bind:value={d.privkey} placeholder="/path/to/privkey.pem" spellcheck="false"/>
		</label>
	{:else}
		<AcmeFields {cert}/>
	{/if}
{/if}
