<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
 import {Plus,Camera} from '@lucide/svelte'
 import {request} from './api'
 import {refresh} from './refresh'
 import {ui} from './state.svelte'
 import Scanner from './Scanner.svelte'
 let key=$state(''),error=$state(''),busy=$state(false),scanning=$state(false)
 async function join(code:string){
  if(!code||busy||scanning)return
  busy=true
  error=''
  try{
   await request('client/join','POST',code,15000)
   key=''
   await refresh()
  }catch{error='Could not join. Check the server connection or use a fresh invitation.'}
  finally{busy=false}
 }
 function finish(code='',message=''){
  scanning=false
  error=message
  if(code)void join(code)
 }
</script>
{#snippet manual()}
 <label class="stack">Invitation key
  <input type="password" placeholder="Paste key" autocapitalize="none" enterkeyhint="go" autocomplete="off" spellcheck={false} disabled={busy||scanning} bind:value={key}/>
 </label>
 <button disabled={busy||scanning||!key.trim()}><Plus size={16}/> Join Hive</button>
{/snippet}
<form class="stack" onsubmit={e=>{e.preventDefault();void join(key.trim())}}>
 <h3>Join a Hive</h3>
 {#if ui.client?.android}
  <button type="button" class="new" disabled={busy||scanning}
   onclick={()=>{key=error='';scanning=true}}>
   <Camera size={19}/> Scan QR code and join
  </button>
  <small>Point the camera at a trusted invitation. Janus joins automatically.</small>
  {#if scanning}<Scanner {finish}/>{/if}
  <details><summary>Paste a key instead</summary>{@render manual()}</details>
 {:else}
  {@render manual()}
 {/if}
 {#if busy}<small role="status">Joining…</small>{/if}
 {#if error}<small role="alert">{error}</small>{/if}
</form>
