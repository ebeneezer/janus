<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
 import {onMount} from 'svelte'
 import {Check} from '@lucide/svelte'
 import {ui} from './state.svelte'
 import {createRepo} from './createRepo'
 let {server,done}:{server:string,done:()=>void}=$props()
 let name=$state(''),error=$state(''),input:HTMLInputElement
 let valid=$derived(/^[A-Za-z0-9][A-Za-z0-9_.-]{0,63}$/.test(name))
 let taken=$derived(ui.repos.some(r=>r.server===server&&r.name.toLowerCase()===name.toLowerCase()))
 onMount(()=>input.focus())
 async function submit(e:SubmitEvent){
  e.preventDefault()
  if(ui.busy||!valid||taken)return
  ui.busy=true
  error=''
  try{await createRepo(server,name);done()}
  catch(e){error=(e as Error).message}
  finally{ui.busy=false}
 }
</script>
<form onsubmit={submit} aria-busy={ui.busy}>
 <label for="repo-name">New repository</label>
 <div class="line">
  <input id="repo-name" bind:this={input} bind:value={name} required disabled={ui.busy}
   oninput={()=>error=''} onkeydown={e=>{if(e.key==='Escape'&&!ui.busy)done()}}
   autocomplete="off" maxlength="64" placeholder="Repository name"/>
  <button class="icon fold" disabled={ui.busy||!valid||taken} aria-label="Create repository" title="Create repository"><Check size={16}/></button>
 </div>
 {#if error||taken}
  <small role="alert">{error||'Name already in use.'}</small>
 {:else}
  <small>{ui.busy?'Creating…':name&&!valid?'Start with A–Z or 0–9. Use letters, digits, dots, hyphens or underscores.':'Encrypted · Managed by Janus'}</small>
 {/if}
</form>
<style>
 .line{flex-wrap:nowrap;margin-block:7px}
 input{min-width:0}
 .fold{position:static}
</style>
