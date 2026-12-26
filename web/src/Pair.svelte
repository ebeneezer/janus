<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
	import RequestAccess from "./RequestAccess.svelte"
	let waiting=$state(false)
	let code=$state(''),busy=$state(false),error=$state('')
	async function pair(event:SubmitEvent){
		event.preventDefault()
		if(busy||waiting)return
		busy=true
		error=''
		try{
			const res=await fetch('/api/client/session',{
				method:'POST',body:code.trim(),cache:'no-store',redirect:'error',signal:AbortSignal.timeout(12000)
			})
			if(res.status===204){location.reload();return}
			error=res.status===401?'Invalid or expired code. Request a new code.':'Browser pairing failed.'
		}catch{error='Cannot reach this client.'}
		finally{code='';busy=false}
	}
</script>

<main>
	<section>
		<h2><img src="/assets/janus-app-icon-256.png" alt="" width="26" height="26">Pair this browser</h2>
		<small class="pad">Pair only over loopback, Tailscale or an SSH tunnel.</small>
		<RequestAccess bind:waiting disabled={busy}/>
		{#if !waiting}
		<form class="pad stack" method="post" onsubmit={pair}>
			<h3>First browser or recovery</h3>
			<p>On the Janus client, run <code>janusd --web-code</code> as root or the service user.
				Append the client port if it differs from 8420.</p>
			<label>One-time code
				<input type="password" autocomplete="one-time-code" spellcheck="false"
					bind:value={code} required maxlength="32" disabled={busy}/>
			</label>
			<small>Use the code within two minutes.</small>
			{#if error}<p role="alert">{error}</p>{/if}
			<button class="primary" disabled={busy||code.trim().length!==32}>{busy?'Pairing…':'Pair browser'}</button>
		</form>
		{/if}
	</section>
</main>
<style>
	main{max-width:440px;padding:18px;justify-content:center}
	small.pad{padding-bottom:0}
	code{color:var(--ink)}
	p[role=alert]{color:var(--danger)}
</style>
