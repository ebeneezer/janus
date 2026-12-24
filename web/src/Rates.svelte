<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
 import {fileRate} from './amounts'
	import type {Transfers} from './rates'
	let {values}:{values?:Transfers}=$props()
	let rows=$derived([['Backup',values?.backup],['Restore',values?.restore]] as const)
</script>
<div class="rates">
	{#each rows as [title,rate]}
		<div title={rate?rate.files+' files · '+rate.bytes+' B':'No file transfers measured'}>
			<small>{title} · files/s · MB/s</small>
			{rate?fileRate(rate.files_per_second)+' · '+(rate.mib_per_second*1.048576).toLocaleString(undefined,{maximumFractionDigits:2}):'—'}
		</div>
	{/each}
</div>
