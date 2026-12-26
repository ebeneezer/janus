<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
	import {ui} from './state.svelte'
	import {request,type Client} from './api'
	import {embedded} from './mobilePort'
	import ClientStatus from './ClientStatus.svelte'
	import './client-card.css'
	let inside=$state(false),focused=$state(false),pinned=$state(false),dismissed=$state(false)
	let card:HTMLDivElement
	let visible=$derived(!dismissed&&(inside||focused||pinned))
	function close(){dismissed=true;pinned=false}
	let revision=0
	async function resume(){
		const client=ui.client
		if(!embedded||!client?.android)return
		const current=++revision
		if(document.hidden)return
		try{
			const {host}=await request<Client>('client')
			if(current===revision&&client===ui.client&&host)client.host=host
		}catch{ /* Keep the last known name while the channel is unavailable. */ }
	}
</script>
<svelte:document onvisibilitychange={resume}/>
<svelte:window onkeydown={e=>{if(e.key==='Escape')close()}}
	onpointerdown={e=>{if(!card.contains(e.target as Node))close()}}/>
<div class="client-card" bind:this={card} role="group" aria-label="Janus client"
	onpointerenter={e=>{if(e.pointerType==='mouse'){inside=true;dismissed=false}}}
	onpointerleave={()=>inside=false}>
	<button class="plain status" aria-expanded={visible} aria-controls="client-telemetry"
		onfocus={e=>{focused=e.currentTarget.matches(':focus-visible');dismissed=false}}
		onblur={()=>{focused=pinned=false}} onclick={()=>{if(pinned)close();else{pinned=true;dismissed=false}}}>
		<i class={{up:ui.online}}></i>
		<span class="crop">{ui.loading?'Connecting':ui.online?ui.client?.host||location.hostname:'Offline'}</span>
	</button>
	<div id="client-telemetry" hidden={!visible}>
		<ClientStatus/>
	</div>
</div>
