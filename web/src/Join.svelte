<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
 import {Plus,Camera,Image} from '@lucide/svelte'
 import {request} from './api'
 import {ui,refresh} from './state.svelte'
 import Scanner from './Scanner.svelte'
 import QrPhoto from './QrPhoto.svelte'
 let key=$state(''),error=$state(''),mode=$state('')
 let disabled=$derived(!!mode)
 async function join(code:string){
  if(!code||disabled)return
  mode='join'
  error=''
  try{
   await request('client/join','POST',code,15000)
   key=''
   await refresh()
  }catch{error='Could not join. Check the server connection or use a fresh invitation.'}
  finally{mode=''}
 }
 function read(source:string){
  if(disabled)return
  key=error=''
  mode=source
 }
 function finish(code='',message=''){
  mode=''
  error=message
  if(code)void join(code)
 }
</script>
{#snippet manual()}
 <label class="stack">Invitation key
  <input type="password" placeholder="Paste key" autocapitalize="none" enterkeyhint="go" autocomplete="off" spellcheck={false} {disabled} bind:value={key}/>
 </label>
 <button disabled={disabled||!key.trim()}><Plus size={16}/> Join Hive</button>
{/snippet}
<form class="stack" onsubmit={e=>{e.preventDefault();void join(key.trim())}}>
 <h3>Join a Hive</h3>
 {#if ui.client?.android}
  <button type="button" class="new" {disabled} onclick={()=>read('scan')}>
   <Camera size={19}/> Scan QR code and join
  </button>
  <button type="button" {disabled} onclick={()=>read('photo')}>
   <Image size={19}/> Choose QR photo
  </button>
  <small>Scan a trusted invitation or choose a photo or screenshot. Janus joins automatically.</small>
  {#if mode==='scan'}<Scanner {finish}/>{:else if mode==='photo'}<QrPhoto {finish}/>{/if}
  <details><summary>Paste a key instead</summary>{@render manual()}</details>
 {:else}
  {@render manual()}
 {/if}
 {#if mode==='join'}<small role="status">Joining…</small>{/if}
 {#if error}<small role="alert">{error}</small>{/if}
</form>
