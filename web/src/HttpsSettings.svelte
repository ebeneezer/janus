<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
	import {onMount} from 'svelte'
	import {Certificates} from './certificates.svelte'
	import CertificateFields from './CertificateFields.svelte'
	import CertificateStatus from './CertificateStatus.svelte'
	const cert=new Certificates()
	onMount(()=>{void cert.update()})
</script>
<div class="stack">
	<h3 id="https-heading">HTTPS &amp; Certificates</h3>
	{#if cert.current}<CertificateStatus report={cert.current}/>{/if}
	<form aria-labelledby="https-heading" onsubmit={event=>{
		event.preventDefault()
		void cert.update(true)
	}}>
		<fieldset disabled={cert.busy} class="stack">
			{#if cert.current}<CertificateFields {cert}/>{/if}
			{#if cert.changed&&cert.issue}<small aria-live="polite">{cert.issue}</small>{/if}
			{#if cert.error}<small role="alert">{cert.error}</small>{/if}
			<div class="line">
				<button type="button" onclick={()=>cert.update()}>Refresh status</button>
				<span class="spacer"></span>
				{#if cert.current}
					<button class="primary" disabled={!cert.ready}>Apply</button>
				{/if}
			</div>
		</fieldset>
	</form>
	{#if cert.busy}<small role="status">Updating HTTPS settings…</small>{/if}
</div>
<style>
	div.stack{border-top:1px solid var(--line);padding-top:14px;overflow-wrap:anywhere}
	.stack{gap:10px}
	fieldset{padding:0}
</style>
