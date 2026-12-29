<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script module lang="ts">
	import {request} from './api'
	const path='client/stream-compression'
	let pending:Promise<unknown>|undefined
</script>
<script lang="ts">
	import {onMount} from 'svelte'
	let value=$state('')
	let busy=$state(false)
	let error=$state('')
	onMount(()=>{void sync()})

	async function sync(next?:string){
		if(busy)return
		busy=true
		error=''
		if(next)value=next
		try{
			pending??=request<unknown>(path,next?'PUT':'GET',next)
			const result=await pending
			if(result!=='none'&&result!=='lz4'&&result!=='zstd')throw Error()
			value=result
		}catch{
			value=''
			error=next?'Could not confirm the change.':'Could not load stream compression.'
		}finally{
			pending=undefined
			busy=false
		}
	}
</script>
<div class="stack">
	<h3>Backup</h3>
	<div class="line">
		<label for="stream-compression">Stream compression</label>
		<select id="stream-compression" {value} disabled={busy||!value}
			onchange={event=>sync(event.currentTarget.value)}>
			{#if !value}<option value="">{error?'Unavailable':'Loading…'}</option>{/if}
			<option value="none">Off</option>
			<option value="lz4">LZ4</option>
			<option value="zstd">Zstandard</option>
		</select>
	</div>
	{#if error}
		<small role="alert">{error}</small>
		<button onclick={()=>sync()}>Reload</button>
	{/if}
</div>
<style>
	.stack{border-top:1px solid var(--line);padding-top:14px;gap:8px}
	select{width:auto;max-width:100%;margin-left:auto}
</style>
