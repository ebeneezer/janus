<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
 import {untrack} from 'svelte'
 import type {Database} from './hostEdit'
 import {select} from "./database"
 let {db}:{db:Database}=$props()
 const initial=untrack(()=>JSON.stringify(db))
 let current=$derived(JSON.stringify(db))
</script>
<label>Database backend
 <select bind:value={()=>db.backend,backend=>select(db,backend)}>
  <option disabled value={null}>Select a backend</option>
  <option value="postgresql">PostgreSQL</option>
  <option value="mariadb">MariaDB</option>
  <option value="mysql">MySQL 8.4</option>
  <option value="sqlite">SQLite</option>
 </select>
</label>
{#if db.backend}
 <small>First add any new target to <code>trusted_endpoints</code> in <code>/etc/janusd.toml</code> on the server.</small>
 {#if db.backend==="sqlite"}
 <label>Local database file<input required placeholder="/path/to/janus.sqlite3" bind:value={db.catalog}/></label>
 <small>Use a private server directory. Approve the path with the sqlite: prefix.</small>
 {:else}
 <label>{db.backend!=="postgresql"?"Host or socket file":"Host or socket directory"}<input required pattern=".*\S.*" bind:value={db.host}/></label>
 <label>Port<input type="number" min="1" max="65535" required bind:value={db.port}/></label>
 <label>Database user<input required pattern=".*\S.*" bind:value={db.user}/></label>
 <small>One account serves all connections.</small>
 <label>Catalog database<input required pattern=".*\S.*" bind:value={db.catalog}/></label>
 <label>State database<input required pattern=".*\S.*" bind:value={db.state}/></label>
 {/if}
 {#if current!==initial}
  {#key current}
   <label><input type="checkbox" required/> Use this trusted database endpoint
    <small>Janus sets up the target. Existing data stays in place.</small>
   </label>
  {/key}
 {/if}
{/if}
<style>
 input[type=checkbox]{width:auto;accent-color:var(--accent)}
 code{overflow-wrap:anywhere}
</style>
