<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
 import {onMount} from 'svelte'
 import {update,check,install} from './updates.svelte'
 let {automatic=false}:{automatic?:boolean}=$props()
 onMount(()=>{
  if(!automatic)return
  const poll=()=>void check()
  poll()
  const timer=setInterval(poll,60000)
  document.addEventListener('visibilitychange',poll)
  window.addEventListener('online',poll)
  return ()=>{
   clearInterval(timer)
   document.removeEventListener('visibilitychange',poll)
   window.removeEventListener('online',poll)
  }
 })
</script>
{#if !automatic}
 <h3>Android preview{update.build?' · Build '+update.build:''}</h3>
 <button disabled={update.busy} onclick={()=>check(true)}>{update.busy?'Please wait…':'Check for updates'}</button>
{/if}
{#if update.ready}
 <button class="primary" disabled={update.busy} onclick={install}>Install Android update · Build {update.ready}</button>
{/if}
{#if update.message&&(!automatic||update.ready)}
 <small role="status">{update.message}</small>
{/if}
