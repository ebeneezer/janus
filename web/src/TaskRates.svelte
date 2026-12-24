<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
 import {fileRate} from './amounts'
 import type {Run} from './runs.svelte'
 import {perSecond,speed} from './taskStats'
 let {r}:{r:Run}=$props()
 const fmt=new Intl.NumberFormat(undefined,{maximumFractionDigits:2})
 let fps=$derived(perSecond(r))
 let average=$derived(speed(r))
</script>
<div class="task-rates">
 <span>Average</span>
 <span><b>{fps==null?'—':fileRate(fps)}</b> files/s</span>
 <span><b>{average==null?'—':fmt.format(average/1e6)}</b> MB/s</span>
</div>
<style>
 .task-rates{grid-column:1/-1;display:flex;align-items:baseline;justify-content:space-between;gap:5px 12px;
 flex-wrap:wrap;font-size:12px;color:var(--muted);border-top:1px solid var(--line);padding-top:9px}
 .task-rates span{white-space:nowrap}
 .task-rates b{display:inline;font-size:13px;color:var(--ink)}
</style>
