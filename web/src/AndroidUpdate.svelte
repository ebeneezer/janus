<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
 import {onMount} from 'svelte'
 import {update,check,install,interval} from './updates.svelte'
 let {automatic=false}:{automatic?:boolean}=$props()
 let pending=$state(false)
 let visible=$state(false)
 $effect(()=>{
  if(!automatic||!visible)return
  const timer=setInterval(()=>void check(),update.seconds*1000)
  return ()=>clearInterval(timer)
 })
 $effect(()=>{
  if(pending&&!update.busy){pending=false;void check()}
 })
 onMount(()=>{
  if(!automatic)return
  void interval().catch(()=>{update.message="Could not load update interval. Using 300 seconds."})
  let blurred=false
  const poll=()=>void check()
  function resume(){
   visible=!document.hidden
   if(document.hidden)return
   blurred=false
   if(update.busy)pending=true
   else poll()
  }
  const blur=()=>{blurred=true;visible=false}
  const focus=()=>{if(blurred)resume()}
  resume()
  document.addEventListener('visibilitychange',resume)
  window.addEventListener('blur',blur)
  window.addEventListener('focus',focus)
  window.addEventListener('online',resume)
  return ()=>{
   document.removeEventListener('visibilitychange',resume)
   window.removeEventListener('blur',blur)
   window.removeEventListener('focus',focus)
   window.removeEventListener('online',resume)
  }
 })
</script>
{#if !automatic}
 <h3>Android{update.build?' · Build '+update.build:''}</h3>
 {#if update.ready}
  <button class="primary" disabled={update.busy} onclick={install}>Install Android update · Build {update.ready}</button>
 {:else}
  <button disabled={update.busy} onclick={()=>check(true)}>{update.busy?'Checking…':'Check for updates'}</button>
 {/if}
 {#if update.message}<small role="status">{update.message}</small>{/if}
{/if}
