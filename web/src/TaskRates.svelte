<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
 import {fileRate,decimal} from './amounts'
 import type {Run} from './runs.svelte'
 import {perSecond,speed} from './taskStats'
 let {r}:{r:Run}=$props()
 const fmt=new Intl.NumberFormat(undefined,{maximumFractionDigits:2})
 let fps=$derived(perSecond(r))
 let average=$derived(speed(r))
 const rate=(v?:number)=>v==null?"—":fmt.format(v/1e6)
</script>
<div class="task-rates">
 <span>Average <b>{rate(average)}</b> MB/s</span>
 <span><b>{fps==null?'—':fileRate(fps)}</b> files/s</span>
 <span>Min <b>{rate(r.range?.[0])}</b> MB/s</span>
 <span>Max <b>{rate(r.range?.[1])}</b> MB/s</span>
 {#if r.compression!=null}<span>Compression <b>{decimal.format(r.compression)}</b></span>{/if}
</div>
<style>
 .task-rates{grid-column:1/-1;display:flex;align-items:baseline;justify-content:space-between;gap:5px 12px;
 flex-wrap:wrap;font-size:12px;color:var(--muted);border-top:1px solid var(--line);padding-top:9px}
 .task-rates span{white-space:nowrap}
 .task-rates b{display:inline;font-size:13px;color:var(--ink)}
</style>
