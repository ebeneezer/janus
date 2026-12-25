<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
 import {untrack} from 'svelte'
 import type {Database} from './hostEdit'
 let {db}:{db:Database}=$props()
 const initial=untrack(()=>JSON.stringify(db))
 let current=$derived(JSON.stringify(db))
</script>
<label>Database backend
 <select bind:value={db.backend}>
  <option disabled value={null}>Select a backend</option>
  <option value="postgresql">PostgreSQL</option>
 </select>
</label>
{#if db.backend==='postgresql'}
 <small>First add any new endpoint to <code>trusted_endpoints</code> in <code>/etc/janusd.toml</code> on the server.</small>
 <label>Host or socket directory<input required pattern=".*\S.*" bind:value={db.host}/></label>
 <label>Port<input type="number" min="1" max="65535" required bind:value={db.port}/></label>
 <label>Database user<input required pattern=".*\S.*" bind:value={db.user}/></label>
 <small>The server uses this account for the catalog, state and indexing.</small>
 <label>Catalog database<input required pattern=".*\S.*" bind:value={db.catalog}/></label>
 <label>State database<input required pattern=".*\S.*" bind:value={db.state}/></label>
 {#if current!==initial}
  {#key current}
   <label><input type="checkbox" required/> Use this trusted database endpoint
    <small>The server will use its existing credentials. Janus will create missing databases. Existing data stays in place.</small>
   </label>
  {/key}
 {/if}
{/if}
<style>
 input[type=checkbox]{width:auto;accent-color:var(--accent)}
 code{overflow-wrap:anywhere}
</style>
