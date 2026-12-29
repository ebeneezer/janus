<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
	import {layout,persist,reset} from './layout.svelte'
</script>
<h3>Appearance</h3>
<div class="line">
	{#each ['auto','light','dark'] as mode}
		<button aria-pressed={mode===layout.theme} onclick={()=>{layout.theme=mode;persist()}}>
			{mode==='auto'?'System':mode==='dark'?'Dark':'Light'}
		</button>
	{/each}
</div>
<p>Column widths and appearance are saved in your Hive for this device.</p>
<button onclick={reset}>Reset layout and theme</button>
