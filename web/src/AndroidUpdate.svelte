<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
	import {request} from './api'
	let busy=$state(false), message=$state('')
	async function check(){
		if(busy)return
		busy=true
		message=''
		try{
			const result=await request<{message:string}>('android/update','POST',undefined,90000)
			message=result.message
		}catch{message='Update check failed. Check your connection and try again.'}
		finally{busy=false}
	}
</script>
<h3>Android preview</h3>
<button disabled={busy} onclick={check}>{busy?'Checking…':'Check for updates'}</button>
{#if message}<p role="status">{message}</p>{/if}
