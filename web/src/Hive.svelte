<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
 import {Trees,Search,Settings} from '@lucide/svelte'
 import {ui} from './state.svelte'
 import {tree} from './servers.svelte'
 import {notice} from './added.svelte'
 import Tree from './Tree.svelte'
 import HostEditor from './HostEditor.svelte'
 import './turn.css'
 let {title}:{title:string}=$props()
 let editing=$derived(!!tree.configure)
 let hosts=$derived(tree.all.map(s=>s.name).sort((a,b)=>a.localeCompare(b)))
</script>
<aside class="zone hive">
 <section>
  <h2>{#if editing}<Settings size={17}/>Host settings{:else}<Trees size={17}/>{title}{/if}</h2>
  <div class="pages">
   <div class={['track',{next:editing}]}>
    <div inert={editing}>
     <div class="pad stack">
      {#if hosts.length}
       <label class="search"><Search size={15}/><input type="search" placeholder="Filter hosts" bind:value={ui.query}/></label>
       {#each hosts.filter(n=>n===notice.name||n.toLowerCase().includes(ui.query.toLowerCase())) as name (name)}
        <Tree {name}/>
       {:else}<small>No matches</small>{/each}
      {:else}
       {#if ui.online}<p>No servers are available in this Hive.</p>{:else}<p>{ui.loading?'Loading…':'Connection unavailable.'}</p>{/if}
      {/if}
     </div>
    </div>
    <div inert={!editing}>
     {#if editing}
      {#key tree.configure}<HostEditor name={tree.configure}/>{/key}
     {/if}
    </div>
   </div>
  </div>
 </section>
</aside>
