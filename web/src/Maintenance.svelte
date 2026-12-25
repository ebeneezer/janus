<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
 import type {Config,Policy} from './hostEdit'
 import RunCompact from './RunCompact.svelte'
 let {p,current}:{p:Policy,current:Config}=$props()
</script>
<details>
 <summary>Repository maintenance</summary>
 <label>Compact every (days)
  <input type="number" min="0" max="3650" step="1" required bind:value={p.compact_days}/>
 </label>
 <small>Reclaim unused space. Legacy append-only repositories cannot release space. Borg 2 cannot undo deletions after compaction.</small>
 <label>Prune every (days)
  <input type="number" min="0" max="3650" step="1" required bind:value={p.prune_interval_days}/>
 </label>
 <label>Retention (days)
  <input type="number" min="0" max="3650" step="1" required bind:value={p.prune_days}/>
 </label>
 <small>Zero disables the corresponding schedule. Zero retention also blocks pruning. Pruning removes older archives outside Trash.</small>
 <RunCompact {current}/>
</details>
