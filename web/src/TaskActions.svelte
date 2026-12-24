<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
 import {Pencil,Copy,Power,Trash2,X,Check,Play,Square} from '@lucide/svelte'
 import {editing} from './editing.svelte'
 import {beginEdit,changeTask} from './taskCommands'
 import {command,progress} from './runs.svelte'
 import {supportsBackup,available} from './peers'
 import {ui} from './state.svelte'
 import type {Header} from './tasks'
 let {row}:{row:Header}=$props()
 let confirm=$state(false),busy=$state(false),error=$state('')
 let active=$derived(progress(row))
 async function run(op:()=>Promise<void>){
  busy=true;error=''
  try{await op();confirm=false}
  catch(e){error=(e as Error).message}
  finally{busy=false}
 }
</script>
{#snippet icon(I:typeof Pencil,label:string,op:()=>void)}
 <button class="icon fold" title={I===Play&&row.kind==="restore"?label+' · Replace existing files':label} aria-label={label}
  disabled={I===Play&&!available(row.server)||busy||ui.busy||editing.loading||!!editing.current&&I!==Square} onclick={op}><I size={16}/></button>
{/snippet}
<div class="task-actions">
 {#if active?.state==='running'}
  {@render icon(Square,'Stop task',()=>run(()=>command(row,true)))}
 {:else if confirm}
  <small>Delete task?</small>
  {@render icon(X,'Keep task',()=>confirm=false)}
  {@render icon(Check,'Confirm deletion',()=>run(()=>changeTask(row,true)))}
 {:else}
  {#if !row.disabled&&(row.kind==='restore'||supportsBackup(row.server))&&active?.state!=='waiting'}
   {@render icon(Play,row.start_ms&&row.start_ms>Date.now()?'Schedule task':'Start task',()=>run(()=>command(row,false)))}
  {/if}
  {@render icon(Pencil,'Edit task',()=>run(()=>beginEdit(row,false)))}
  {@render icon(Copy,'Duplicate task',()=>run(()=>beginEdit(row,true)))}
  {@render icon(Power,row.disabled?'Enable task':'Disable task',()=>run(()=>changeTask(row,false)))}
  {@render icon(Trash2,'Delete task',()=>confirm=true)}
 {/if}
</div>
{#if error}<small role="alert">{error}</small>{/if}
