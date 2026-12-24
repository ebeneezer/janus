<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
 import {request} from './api'
 let {server,disabled}:{server:string,disabled:boolean}=$props()
 let key=$state(''),error=$state(''),busy=$state(false)
 $effect(()=>{
  if(!key)return
  const timer=setTimeout(()=>key='',600000)
  return ()=>clearTimeout(timer)
 })
 async function issue(){
  error=''
  busy=true
  try{
   key=await request<string>('client/invite','POST',server)
  }catch{error='Could not create an invitation.'}
  finally{busy=false}
 }
</script>
<div class="pad stack">
 <h3>Janus Hive</h3>
 {#if key}
  <label class="stack">Single use · Valid for 10 minutes
   <input type="text" readonly autocomplete="off" spellcheck={false} value={key} aria-label="Invitation key" onclick={e=>e.currentTarget.select()} onfocus={e=>e.currentTarget.select()}/>
  </label>
  <small>Paste this key into Join Hive on the new client. Membership grants full access to the Hive.</small>
 {:else}
  <button type="button" onclick={issue} disabled={busy||disabled}>Create invitation key</button>
  <small>A new key replaces any unused invitation from this server.</small>
 {/if}
 {#if error}<small role="alert">{error}</small>{/if}
</div>
<style>
 div{gap:8px;border-bottom:1px solid var(--line)}
</style>
