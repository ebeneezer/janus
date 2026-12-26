<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
	import type {Certificates} from './certificates.svelte'
	let {cert}:{cert:Certificates}=$props()
	let d=$derived(cert.draft)
</script>
{#if d.mode==='custom'}
	<label>ACME directory URL
		<input required type="url" bind:value={d.directory} oninput={()=>d.terms=false}
			placeholder="https://ca.example.org/directory" spellcheck="false"/>
	</label>
{/if}
<label class="line">
	<input type="checkbox" checked={cert.dns} onchange={e=>cert.challenge(e.currentTarget.checked)}/>
	Use Cloudflare DNS-01
</label>
{#if cert.dns}
	<label>Cloudflare zone ID
		<input required bind:value={d.zone} spellcheck="false" placeholder="32 hexadecimal characters"/>
	</label>
	<label>Restricted API token
		<input type="password" autocomplete="new-password" bind:value={cert.token}
			required={!cert.stored} placeholder={cert.stored?'Leave blank to keep saved token':''}/>
		<small>Allow DNS edits for this zone only.</small>
	</label>
{:else}
	<small>HTTP-01 requires the certificate authority to reach this host on port 80.</small>
{/if}
<label class="line">
	<input type="checkbox" required bind:checked={d.terms}/>
	<span>I accept the certificate authority’s terms of service.</span>
</label>
<style>
	.line{flex-wrap:nowrap}
	input[type=checkbox]{width:16px;height:16px;flex:none;margin:0;accent-color:var(--accent)}
</style>
