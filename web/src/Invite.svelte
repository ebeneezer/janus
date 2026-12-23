<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
 import {request} from './api'
 import {tree} from './servers.svelte'
 import {ui} from './state.svelte'
 import {onDestroy} from 'svelte'
 let server=$derived(ui.active||tree.opened||tree.all[0]?.name)
 let key=$state(''),error=$state(''),busy=$state(false)
 let timer:ReturnType<typeof setTimeout>
 onDestroy(()=>clearTimeout(timer))
 async function issue(){
  error=''
  busy=true
  try{
   key=await request<string>('client/invite','POST',server)
   timer=setTimeout(()=>key='',600000)
  }catch{error='Could not create an invitation.'}
  finally{busy=false}
 }
</script>
{#if server}
 <h3>Janus Hive · {server}</h3>
 {#if key}
  <label class="stack">Single use · Valid for 10 minutes
   <input type="text" readonly value={key} aria-label="Invitation key" onclick={e=>e.currentTarget.select()} onfocus={e=>e.currentTarget.select()}/>
  </label>
  <small>Copy this key to the new client. Membership grants full access to the Hive.</small>
 {:else}
  <button onclick={issue} disabled={busy}>Create invitation key</button>
  <small>A new key replaces any unused invitation from this server.</small>
 {/if}
 {#if error}<small role="alert">{error}</small>{/if}
{/if}
