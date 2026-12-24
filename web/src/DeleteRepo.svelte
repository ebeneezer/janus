<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
 import {Trash2,X,Check} from '@lucide/svelte'
 import {ui} from './state.svelte'
 import type {Repo} from './api'
 import {removeRepo} from './createRepo'
 let {repo,focus,active,disabled}:{repo:Repo,focus:string,active:boolean,disabled:boolean}=$props()
 let confirm=$state(''),error=$state('')
 let target=$derived(repo.erase||repo.name)
 let warning=$derived(repo.erase?'Permanently delete repository and all archives?':repo.trashDays?'Trash · '+repo.trashDays+' d?':'Move to Trash?')
 async function remove(){
  if(ui.busy||disabled||target!==confirm)return
  ui.busy=true
  try{await removeRepo(focus,repo.name,confirm,active)}
  catch(e){error=(e as Error).message}
  finally{ui.busy=false}
 }
</script>
{#snippet icon(I:typeof Trash2,hint:string,op:()=>void)}
 <button class="icon fold" title={hint} aria-label={hint} disabled={ui.busy||disabled&&I!==X} onclick={op}>
  <I size={16}/>
 </button>
{/snippet}
{#if confirm===target}
 <div class="confirm" role="group" aria-label={warning}>
  <small>{warning}</small>
  {@render icon(X,'Keep repository',()=>{confirm='';error=''})}
  {@render icon(Check,'Confirm deletion',remove)}
  {#if error}<small role="alert">{error}</small>{/if}
 </div>
{:else}
 <span class="remove-action">
  {@render icon(Trash2,'Delete repository '+repo.name,()=>confirm=target)}
 </span>
{/if}
<style>
 .fold{position:static}
 .confirm{width:100%;display:grid;grid-template-columns:minmax(0,1fr) auto auto;align-items:center;padding:0 0 6px 9px}
 small{color:var(--danger);overflow-wrap:anywhere}
 [role=alert]{grid-column:1/-1;padding:6px 0}
 .remove-action{display:flex}
 @media(hover:hover){
  .remove-action{transition:opacity var(--transition-time)}
  :global(.repo-line:not(:hover):not(:focus-within)) .remove-action{opacity:0;pointer-events:none}
 }
 @media(prefers-reduced-motion:reduce){.remove-action{transition:none}}
</style>
