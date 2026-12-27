<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
 import {QrCode,ChevronDown,ChevronUp} from '@lucide/svelte'
 import QrInput from './QrInput.svelte'
 let open=$state(false),success=$state(false)
 let button:HTMLButtonElement
 function added(){
  open=false
  success=true
  button.focus()
 }
</script>
<div class="stack">
 <button bind:this={button} aria-expanded={open} onclick={()=>{success=false;open=!open}}>
  <QrCode size={17}/> Add server by QR <span class="spacer"></span>
  {#if open}<ChevronUp size={16}/>{:else}<ChevronDown size={16}/>{/if}
 </button>
 {#if open}
  <div class="join stack">
   <p>Use only the first QR code from a trusted new server. Scanning or importing it grants the server full access to this Hive.</p>
   <QrInput {added}/>
  </div>
 {:else if success}
  <p role="status">Server added to the Hive.</p>
 {/if}
</div>
<style>
 .stack{gap:10px;overflow-wrap:anywhere}
</style>
