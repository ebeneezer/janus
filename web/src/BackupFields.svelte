<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
 import type {Policy} from './hostEdit'
 import Compression from './Compression.svelte'
 let {p}:{p:Policy}=$props()
</script>
<details>
 <summary>Backup settings</summary>
 <Compression {p}/>
 <label>Parallel backups
  <input type="number" required min="1" max="32" bind:value={p.parallel}/>
 </label>
 <div class="pair">
  <label>Lock wait (s)
   <input type="number" required min="0" max="600" bind:value={p.lock_seconds}/>
  </label>
  <label>Idle timeout (s)
   <input type="number" required min="10" max="3600" bind:value={p.idle_seconds}/>
  </label>
 </div>
 <label>New repository quota (GB)
  <input type="number" required min="0" max="1000000" bind:value={p.quota_gb}/>
  <small>0 means unlimited. Encrypted and managed by Janus.</small>
 </label>
 <label>Trash retention (days)
  <input type="number" required min="0" max="3650" bind:value={p.purge_days}/>
  <small>0 pauses expiry in Trash. Deleting a Janus-managed repository is always permanent.</small>
 </label>
</details>
<style>
 .pair{display:grid;grid-template-columns:repeat(auto-fit,minmax(min(110px,100%),1fr));gap:8px}
 .pair label{display:flex;flex-direction:column;justify-content:flex-end}
</style>
