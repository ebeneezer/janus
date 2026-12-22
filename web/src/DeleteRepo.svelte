<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
 import {Trash2,X,Check} from '@lucide/svelte'
 import {ui} from './state.svelte'
 import type {Repo} from './api'
 import {removeRepo} from './createRepo'
 let {repo,focus,active,disabled}:{repo:Repo,focus:string,active:boolean,disabled:boolean}=$props()
 let opened=$state(false),confirm=$state(''),error=$state('')
 let hint=$derived(opened?'Cancel deletion':'Delete repository '+repo.name)
 async function remove(e:SubmitEvent){
  e.preventDefault()
  if(ui.busy||disabled||confirm!==repo.name)return
  ui.busy=true
  try{await removeRepo(focus,repo.name,confirm,active)}
  catch(e){error=(e as Error).message}
  finally{ui.busy=false}
 }
</script>
<button class="icon fold" title={hint} aria-label={hint} disabled={ui.busy||!opened&&disabled}
 onclick={()=>{opened=!opened;confirm=error=''}}>
 {#if opened}<X size={16}/>{:else}<Trash2 size={16}/>{/if}
</button>
{#if opened}
 <form onsubmit={remove}>
  <label>Move {repo.name} to Trash?
   <small>{repo.trashDays?'Permanent deletion after '+repo.trashDays+' days.':'Automatic deletion paused.'} Name remains reserved.</small>
   <input placeholder="Type the repository name" bind:value={confirm} disabled={ui.busy}/>
  </label>
  <button class="icon fold" disabled={disabled||ui.busy||confirm!==repo.name} title="Move to Trash" aria-label="Move to Trash"><Check size={16}/></button>
  {#if error}<small role="alert">{error}</small>{/if}
 </form>
{/if}
<style>
 .fold{position:static}
 form{display:flex;align-items:end;gap:6px;flex-wrap:wrap;flex-basis:100%;padding:8px}
 label{flex:1;min-width:0;overflow-wrap:anywhere}
 [role=alert]{width:100%}
</style>
