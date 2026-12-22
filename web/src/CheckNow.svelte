<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
 import {RefreshCw} from '@lucide/svelte'
 import {request} from './api'
 import type {Indexer} from './indexing.svelte'
 let {server,info}:{server:string,info?:Indexer}=$props()
 let busy=$state(false),error=$state(false)
 let checking=$derived(busy||Object.values(info?.repositories??{}).some(r=>r.stage==='checking'))
 let hint=$derived(!info?.enabled?'Indexer unavailable':checking?'Checking repositories…':'Check repositories now')
 async function run(){
  busy=true
  error=false
  try{
   await request('client/hosts/'+encodeURIComponent(server)+'/check','POST',{})
   window.dispatchEvent(new Event('janus-check'))
   await new Promise(resolve=>setTimeout(resolve,850))
  }catch{error=true}
  finally{busy=false}
 }
</script>
<button class="icon fold" title={hint} aria-label={hint} aria-busy={checking}
 disabled={!info?.enabled||checking} onclick={run}><RefreshCw size={16}/></button>
{#if error}<small role="alert">Could not start check.</small>{/if}
