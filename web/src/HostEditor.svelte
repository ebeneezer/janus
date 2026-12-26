<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
 import {onMount} from 'svelte'
 import {ArrowLeft,RefreshCw} from '@lucide/svelte'
 import {tree} from './servers.svelte'
 import {settings,type Config} from './hostEdit'
 import HostForm from './HostForm.svelte'
 import Invite from './Invite.svelte'
 let {name}:{name:string}=$props()
 let current=$state<Config>()
 let busy=$state(false),error=$state('')
 async function load(){
  busy=true
  error=''
  try{current=await settings(name)}
  catch{error='Cannot load host settings.'}
  finally{busy=false}
 }
 let back:HTMLButtonElement
 onMount(()=>{back.focus({preventScroll:true});void load()})
</script>
<div class="switches line">
 <button class="plain" bind:this={back} disabled={busy} onclick={()=>tree.configure=''}>
  <ArrowLeft size={16}/>Hosts
 </button>
 <span class="crop" title={name}>{name}</span>
</div>
{#if current}
 {#key name}<Invite server={name} disabled={busy}/>{/key}
 <HostForm {current} bind:busy/>
{:else if error}
 <div role="alert">{error}<button disabled={busy} onclick={load}><RefreshCw size={14}/>Retry</button></div>
{:else}<p class="pad">Loading…</p>{/if}
<style>
 .switches{padding:7px 10px;gap:4px;justify-content:space-between}
 .crop{padding-right:5px;font-weight:600}
</style>
