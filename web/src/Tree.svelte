<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
 import {editing} from './editing.svelte'
 import {Server,Settings} from '@lucide/svelte'
 import {tree} from './servers.svelte'
 import Switch from './Switch.svelte'
 import {hostClick} from './hostClick'
 import {ui} from './state.svelte'
 let {name}:{name:string}=$props()
 let selected=$derived((editing.current?.server||ui.active||tree.opened)===name)
 let series=$derived(tree.all.find(s=>s.name===name)?.borg_version)
</script>
<div>
 <div class={['host',{selected}]}>
  <button class="row" title={name} aria-label={name} aria-pressed={selected} disabled={ui.busy}
   onclick={()=>hostClick(name,selected&&!ui.active)}>
   <span class="tile"><Server size={18}/></span>
   <span class="crop">{name}<small>{series?'Borg '+(series==='1'?'1.4':'2.x'):'Unavailable'}</small></span>
  </button>
  <button class="icon" title={'Edit host '+name} aria-label={'Edit host '+name} disabled={ui.busy}
   onclick={()=>{tree.pending='';tree.configure=name}}>
   <Settings size={16}/>
  </button>
 </div>
 {#if tree.pending===name}<Switch {name}/>{/if}
</div>
<style>
 .host{display:flex;align-items:center;gap:3px;border-radius:8px}
 .host.selected,.host:hover{background:var(--pale)}
 .host.selected button,.host:hover button{color:var(--accent)}
 .row{min-width:0}
 .icon{border-color:transparent;color:var(--muted);background:transparent}
 .icon:hover{background:var(--pale);color:var(--accent);border-color:var(--accent)}
</style>
