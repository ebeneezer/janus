<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
 import type {Policy} from './hostEdit'
 let {p,old}:{p:Policy,old:number}=$props()
</script>
<details>
 <summary>Task cleanup</summary>
 <label>Keep completed tasks (days)
  <input type="number" min="0" max="3650" step="1" required bind:value={p.completed_task_days}/>
 </label>
 <small>Zero disables cleanup. At 00:00 UTC the server removes only successful one-time backup and restore tasks after this many days. Archives and files are kept.</small>
</details>
{#if p.completed_task_days>0&&p.completed_task_days!==old}
 {#key p.completed_task_days}
  <label><input type="checkbox" required/> Confirm automatic deletion of completed one-time tasks after {p.completed_task_days} {p.completed_task_days===1?'day':'days'}.</label>
 {/key}
{/if}
<style>input[type=checkbox]{width:auto;accent-color:var(--accent)}</style>
