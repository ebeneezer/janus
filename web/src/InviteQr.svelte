<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
 import InviteSymbol from "./InviteSymbol.svelte"
 let {ticket,remaining,fraction}:{ticket:string,remaining:number,fraction:number}=$props()
 const pad=(n:number)=>String(n).padStart(2,"0")
</script>
<InviteSymbol {ticket} {fraction}/>
<div class="instructions">
 <strong>Single use · <span role="timer">{pad(Math.floor(remaining/60))}:{pad(remaining%60)} left</span></strong>
 <span>Choose <strong>Scan QR code and join</strong> on Android or Linux. You can also import a screenshot. Include the white border.</span>
 <small>Membership grants full Hive access.</small>
</div>
<style>
 [role=timer]{font-variant-numeric:tabular-nums}
 .instructions{display:grid;gap:8px}
</style>
