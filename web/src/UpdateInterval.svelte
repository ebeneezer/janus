<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
	import {onMount} from 'svelte'
	import {request} from './api'
	const path='client/update-interval'
	let seconds=$state<number>()
	let saved=$state<number>()
	let busy=$state(false)
	let message=$state('')
	let error=$state('')
	const valid=$derived(seconds!==undefined&&Number.isInteger(seconds)&&seconds>=30&&seconds<=86400)
	onMount(()=>{void sync()})

	async function sync(write=false){
		if(busy||write&&!valid)return
		busy=true
		error=message=''
		try{
			saved=seconds=await request<number>(path,write?'PUT':'GET',write?seconds:undefined)
			if(write)message='Update interval saved.'
		}catch{
			error=write?'Could not save the interval. Try again.':'Could not load the update interval.'
		}finally{busy=false}
	}
</script>
<form class="stack" onsubmit={event=>{event.preventDefault();void sync(true)}}>
	<h3>Software updates</h3>
	<div class="line">
		<label for="update-interval">Check every</label>
		<input id="update-interval" type="number" inputmode="numeric" min="30" max="86400" step="1"
			required disabled={busy||saved===undefined} bind:value={seconds} aria-describedby="interval-range"
			oninput={()=>{error=message=''}}/>
		<span>seconds</span>
		<button disabled={busy||!valid||seconds===saved}>Save</button>
	</div>
	<small id="interval-range">30–86400 whole seconds. Default 300.</small>
	{#if error}<small role="alert">{error}</small>
		{#if saved===undefined}<button type="button" onclick={()=>sync()}>Retry</button>{/if}
	{:else if message}<small role="status">{message}</small>{/if}
</form>
<style>
	form.stack{border-top:1px solid var(--line);padding-top:14px;gap:8px}
	.line{flex-wrap:wrap}
	input{width:6rem;max-width:100%}
</style>
