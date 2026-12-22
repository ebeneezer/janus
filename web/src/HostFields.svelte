<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
 import BackupFields from './BackupFields.svelte'
 import type {Host} from './hostEdit'
 let {host}:{host:Host}=$props()
</script>
<label>Host name<input bind:value={host.name} required maxlength="128"/></label>
<label>Listen address
 <input value={host.bind??''} oninput={e=>host.bind=e.currentTarget.value.trim()||null}
  placeholder="IP:port" required={!!host.bind}/>
</label>
<label>Borg version
 <select bind:value={host.borg_version} onchange={e=>{if(e.currentTarget.value!=='1')host.indexer.enabled=false}}>
  {#if !host.borg_version}<option value={null}>Unset</option>{/if}
  <option value="1">Borg 1.4</option>
  <option value="2">Borg 2.x</option>
 </select>
</label>
<label>Log level
 <select value={host.loglevel??3} onchange={e=>host.loglevel=Number(e.currentTarget.value)}>
  <option value={1}>1 · Errors</option>
  <option value={2}>2 · Warnings</option>
  <option value={3}>3 · Info</option>
  <option value={4}>4 · Debug</option>
 </select>
</label>
<div>
 <label class="enable"><input type="checkbox" disabled={host.borg_version!=='1'} bind:checked={host.indexer.enabled}/>Indexer</label>
 {#if host.borg_version!=='1'}<small>Indexing requires Borg 1.4.</small>{/if}
 <label>Check interval (s)
  <input type="number" min="1" max="86400" required step="1" bind:value={host.indexer.interval_seconds}/>
 </label>
</div>
{#if host.backup&&host.borg_version==='1'}<BackupFields p={host.backup}/>{/if}
<style>
 div{border-block:1px solid var(--line);padding:13px 0}
 .enable{display:flex;align-items:center;gap:9px;margin-bottom:10px}
 .enable input{margin:0;width:16px;height:16px;accent-color:var(--accent)}
</style>
