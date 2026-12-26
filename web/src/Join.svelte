<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
 import {Plus} from '@lucide/svelte'
 import {request} from './api'
 import {refresh} from './refresh'
 import {ui} from './state.svelte'
 import PhotoInvite from './PhotoInvite.svelte'
 let mobile=$derived(ui.client?.mobile)
 let key=$state(''),busy=$state(false),error=$state(''),joining=$state(false)
 async function join(){
  if(!key.trim()||busy)return
  busy=joining=true
  error=''
  try{
   await request('client/join','POST',key.trim(),15000)
   key=''
   await refresh()
  }catch{error='Could not join. Check the server connection or use a fresh invitation.'}
  finally{busy=joining=false}
 }
</script>
{#snippet manual()}
 <label class="stack">Invitation key
  <input type="password" placeholder="Paste key" autocapitalize="none" enterkeyhint="go" autocomplete="off" spellcheck={false} disabled={busy} bind:value={key}/>
 </label>
{/snippet}
<form class="stack" onsubmit={e=>{e.preventDefault();void join()}}>
 <h3>Join a Hive</h3>
 {#if mobile}
  <PhotoInvite {mobile} bind:busy bind:key bind:error/>
  <details><summary>Paste a key instead</summary>{@render manual()}</details>
 {:else}
  {@render manual()}
 {/if}
 {#if busy&&!joining}<small role="status">Waiting for the photo and reading the QR code…</small>{/if}
 {#if error}<small role="alert">{error}</small>{/if}
 <button class={{primary:mobile&&!!key}} disabled={busy||!key.trim()}><Plus size={16}/> {joining?'Joining…':'Join Hive'}</button>
</form>
