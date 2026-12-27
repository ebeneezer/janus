<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
 import {QrCode,ChevronDown,ChevronUp} from '@lucide/svelte'
 import QrInput from './QrInput.svelte'
 import {notice,listed,added} from './added.svelte'
 let open=$state(false)
</script>
<div class="stack">
 {#if notice.name}
  <p role="status">QR code accepted. <strong>{notice.name}</strong>
   {listed()?'is in Servers.':'will appear in Servers. No need to scan again.'}</p>
 {/if}
 <button aria-expanded={open} disabled={!!notice.name&&!listed()} onclick={()=>{notice.name='';open=!open}}>
  <QrCode size={17}/> Add server by QR <span class="spacer"></span>
  {#if open}<ChevronUp size={16}/>{:else}<ChevronDown size={16}/>{/if}
 </button>
 {#if open}
  <div class="join stack">
   <p>Use only the first QR code from a trusted new server. Scanning or importing it grants the server full access to this Hive.</p>
   <QrInput added={name=>{open=false;added(name)}}/>
  </div>
 {/if}
</div>
<style>
 .stack{gap:10px;overflow-wrap:anywhere}
</style>
