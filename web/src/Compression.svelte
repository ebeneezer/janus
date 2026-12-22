<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
 import type {Policy} from './hostEdit'
 let {p}:{p:Policy}=$props()
 let range=$derived(p.compression==='zstd'?[1,22]:p.compression==='zlib'?[0,9]:p.compression==='lzma'?[0,6]:null)
 function change(e:Event){
  p.compression=(e.currentTarget as HTMLSelectElement).value
  p.auto=false
  p.level=p.compression==='zstd'?3:6
 }
</script>
<label>Compression
 <select value={p.compression} onchange={change}>
  <option value="lz4">LZ4 · Fast</option>
  <option value="zstd">Zstandard</option>
  <option value="zlib">zlib</option>
  <option value="lzma">LZMA</option>
  <option value="none">None</option>
 </select>
 <small>Applies to new Borg chunks.</small>
</label>
{#if range}
 <label>Level · {p.level}
  <input type="range" min={range[0]} max={range[1]} bind:value={p.level}/>
 </label>
 <label class="line"><input type="checkbox" bind:checked={p.auto}/>Skip incompressible data</label>
{/if}
<style>
 input{accent-color:var(--accent)}
 input[type=range]{padding:0}
 input[type=checkbox]{width:auto;margin:0}
</style>
