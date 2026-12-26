<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
	import {response} from './api'
	import type {Report} from './certificates'
	let {report}:{report:Report}=$props()
	const date=(seconds:number)=>seconds?new Date(seconds*1000).toLocaleString():'—'
	let busy=$state(false)
	let error=$state('')
	async function download(){
		busy=true
		error=''
		try{
			const r=await response('client/https/ca')
			const file=await r.blob()
			if(r.redirected||!file.size||file.type!=='application/pkix-cert')
				throw Error('Certificate unavailable. Refresh status.')
			const a=document.createElement('a')
			a.download='Janus-CA.cer'
			a.href=URL.createObjectURL(file)
			try{a.click()}finally{requestAnimationFrame(()=>URL.revokeObjectURL(a.href))}
		}catch(e){
			error=e instanceof Error?e.message:String(e)
		}finally{busy=false}
	}
</script>
<div aria-live="polite">
	<dl>
		<dt>Active provider</dt><dd>{report.provider||'—'}</dd>
		<dt>HTTPS URL</dt><dd>{report.url||'—'}</dd>
		<dt>Expires</dt><dd>{date(report.expires)}</dd>
		<dt>Next renewal</dt><dd>{date(report.renew)}</dd>
	</dl>
	{#if report.status}<p>{report.status}</p>{/if}
	{#if report.provider==='Janus Hive'}
		<button type="button" class="new" disabled={busy} onclick={download}>Download Janus Certificate</button>
		{#if error}<small role="alert">{error}</small>{/if}
	{/if}
</div>
<style>
	div{border-radius:8px;background:var(--panel);padding:10px 12px}
	dl{display:grid;grid-template-columns:auto minmax(0,1fr);gap:4px 12px;font-size:13px;margin:0}
	dt{color:var(--muted)}
	dd{margin:0;user-select:text}
	p{border-top:1px solid var(--line);padding-top:7px;margin-top:7px;color:var(--ink)}
	button{width:100%;margin-top:8px}
	@media(max-width:350px){dl{grid-template-columns:1fr}}
</style>
