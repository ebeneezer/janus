<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
 import {Settings} from '@lucide/svelte'
 import {ui} from './state.svelte'
 import {update} from './updates.svelte'
 const ready=$derived(ui.client?.android && update.ready>0)
 const pending=$derived(ui.browsers.length>0)
 const label=$derived((pending?'Client settings · Browser access request':'Settings')+
  (ready?' · Update available · Build '+update.ready:''))
</script>

<button class={["icon",{ready:ready||pending}]} aria-label={label} title={label} aria-pressed={ui.settings}
 disabled={ui.busy} onclick={()=>{ui.settings=!ui.settings}}>
 <Settings size={17}/>
</button>

<style>
 button.ready{position:relative;background:#005f54;color:white;border-color:#005f54}
 .ready::after{content:'';position:absolute;top:-3px;right:-3px;width:9px;height:9px;
  border:2px solid var(--paper);background:#f5aa29;border-radius:50%}
 @media(prefers-reduced-motion:no-preference){
  .ready{animation:available 1.8s ease-in-out infinite}
  @keyframes available{
   0%,100%{background:#005f54;color:white;box-shadow:0 0 0 1px #00796b}
   50%{background:#ddfaf2;color:#004d42;box-shadow:0 0 0 4px #00977e40}
  }
 }
</style>
