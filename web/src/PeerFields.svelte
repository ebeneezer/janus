<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
 import ExclusionStatus from "./ExclusionStatus.svelte"
 import {tree} from "./servers.svelte"
 import type {Host} from './hostEdit'
 import {Plus,X} from '@lucide/svelte'
 let {host}:{host:Host}=$props()
 const groups=['clients','replicas'] as const
 let names=$state({clients:'',replicas:''})
</script>
<details>
 <summary>Network members</summary>
 <ExclusionStatus name={tree.configure}/>
 <small>Device certificates must already be installed.</small>
 {#each groups as group}
  <h3>{group==='clients'?'Clients · IP on record':'Replicas · IP:port'}</h3>
  {#each Object.keys(host[group]) as name (name)}
   <label>{name}
    <span><input required bind:value={host[group][name]}/>
     <button type="button" class="icon" aria-label={'Remove '+name} onclick={()=>delete host[group][name]}><X size={14}/></button>
    </span>
   </label>
  {/each}
  <span>
   <input aria-label={'New name for '+group} placeholder="Device name" bind:value={names[group]}/>
   <button class="icon" type="button" aria-label={'Add to '+group} disabled={!names[group].trim()||names[group].trim() in host.clients||names[group].trim() in host.replicas}
    onclick={()=>{host[group][names[group].trim()]='';names[group]=''}}><Plus size={14}/></button>
  </span>
 {/each}
</details>
<style>
 details{min-width:0;overflow-wrap:anywhere}
 h3{font-size:13px;margin-top:14px}
 small,span{margin-top:7px}
 span{display:flex;gap:4px}
 input{padding:8px;min-width:0;font-size:13px;font-weight:400}
</style>
