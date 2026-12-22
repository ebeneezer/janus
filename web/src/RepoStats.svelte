<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
 import {Clock3,Files,HardDrive} from '@lucide/svelte'
 import {amount,files,timestamp} from './amounts'
 import type {Metrics} from './peers'
 let {stats}:{stats?:Metrics}=$props()
</script>
{#if stats}
 <small class="totals">
  <span title={'Logical size · '+BigInt(stats.bytes).toLocaleString()+' bytes'}><HardDrive size={13}/>{amount(stats.bytes)}</span>
  <span title="Files in the merged tree"><Files size={13}/>{files(stats.files)}</span>
  <span title={stats.written?'Last backup · '+new Date(stats.written).toLocaleString():'No published backup'}>
   <Clock3 size={13}/>{stats.written?timestamp(new Date(stats.written)):'No backup'}
  </span>
 </small>
{:else}
 <small>Statistics unavailable</small>
{/if}
<style>
 .totals{display:flex;flex-wrap:wrap;gap:4px 13px;margin-top:5px;font-variant-numeric:tabular-nums}
 span{display:inline-flex;align-items:center;gap:5px}
</style>
