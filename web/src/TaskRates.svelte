<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
 import type {Run} from './runs.svelte'
 let {r,active}:{r:Run,active:boolean}=$props()
 const fmt=new Intl.NumberFormat(undefined,{maximumFractionDigits:2,minimumFractionDigits:2})
 let fps=$derived(r.files_per_second??(r.elapsed?(r.files??0)*1000/r.elapsed:undefined))
 let speed=$derived(active?r.rate:r.average??r.rate)
</script>
<div class="task-rates">
 <span>{active?'Now':'Average'}</span>
 <span><b>{fps==null?'—':fmt.format(fps)}</b> files/s</span>
 <span><b>{speed==null?'—':fmt.format(speed/1048576)}</b> MiB/s</span>
</div>
<style>
 .task-rates{grid-column:1/-1;display:flex;align-items:baseline;justify-content:space-between;gap:5px 12px;
 flex-wrap:wrap;font-size:12px;color:var(--muted);border-top:1px solid var(--line);padding-top:9px}
 .task-rates span{white-space:nowrap}
 .task-rates b{display:inline;font-size:13px;color:var(--ink)}
</style>
