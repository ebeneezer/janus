<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
 import {CircleCheck,Clock3,X} from '@lucide/svelte'
 import {notice,listed} from './added.svelte'
 import {ui} from './state.svelte'
 const ready=$derived(listed())
</script>

{#if notice.name&&!ui.settings}
 <div class="added">
  <span role="status" aria-live="polite" aria-atomic="true">
   {#if ready}<CircleCheck size={19}/>{:else}<Clock3 size={19}/>{/if}
   <span>QR code accepted.
    {#if ready} <strong>{notice.name}</strong> added to Servers.
    {:else} Waiting for <strong>{notice.name}</strong> to appear in Servers. No need to scan again.{/if}
   </span>
  </span>
   <button class="icon" aria-label="Dismiss confirmation" onclick={()=>notice.name=''}><X size={17}/></button>
 </div>
{/if}
<style>
 .added,[role=status]{display:flex;align-items:center;gap:10px}
 .added{padding:7px 14px;background:var(--pale);color:var(--accent);justify-content:space-between}
 [role=status]{min-width:0;overflow-wrap:anywhere}
 [role=status] :global(svg){flex:none}
</style>
