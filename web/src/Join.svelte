<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
 import {Plus} from '@lucide/svelte'
 import {request} from './api'
 import {refresh} from './refresh'
 import {ui} from './state.svelte'
 let android=$derived(ui.client?.android)
 let key=$state(''), busy=$state(false), error=$state('')
 async function join(){
  if(!key.trim()||busy)return
  busy=true
  error=''
  try{
   await request('client/join','POST',key.trim(),15000)
   key=''
   await refresh()
  }catch{error='Could not join. Check the invitation and server connection.'}
  finally{busy=false}
 }
</script>
<form class="stack" onsubmit={e=>{e.preventDefault();void join()}}>
 <h3>Join a Hive</h3>
 {#if android}<p>Paste a one-time invitation from a connected Janus server. It expires after ten minutes.</p>{/if}
 <label class="stack">Invitation key
  <input type="password" placeholder="Paste key" autocapitalize="none" enterkeyhint="go" autocomplete="off" spellcheck={false} bind:value={key}/>
 </label>
 <button disabled={busy||!key.trim()}><Plus size={16}/> {busy?'Joining…':'Join Hive'}</button>
 {#if error}<small role="alert">{error}</small>{/if}
</form>
