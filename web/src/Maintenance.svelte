<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
 import type {Config,Policy} from './hostEdit'
 import RunCompact from './RunCompact.svelte'
 let {p,current}:{p:Policy,current:Config}=$props()
 let old=$derived(current.host.backup)
 let pruning=$derived(p.prune_interval_days>0&&p.prune_days>0)
 let changed=$derived(pruning&&(p.prune_interval_days!==old?.prune_interval_days||p.prune_days!==old?.prune_days))
 let compact=$derived(p.compact_days>0&&p.compact_days!==old?.compact_days)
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
{#if changed||compact}
 {#key [p.compact_days,p.prune_interval_days,p.prune_days].join()}
  <label><input type="checkbox" required/> Confirm scheduled {changed?'archive deletion':''}{changed&&compact?' and ':''}{compact?'permanent space reclamation':''} on this server.</label>
 {/key}
{/if}
<style>input[type=checkbox]{width:auto;accent-color:var(--accent)}</style>
