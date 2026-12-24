<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
	import {X} from '@lucide/svelte'
	import type {Picker} from './picker.svelte'
import BackupSize from "./BackupSize.svelte"
	let {p}:{p:Picker}=$props()
</script>
<BackupSize paths={p.selected.join("\n")}/>
<details>
	<summary>{p.selected.length} selected</summary>
	<div class="localrows">
		{#each p.selected as path}
			<div class="localrow">
				<span>{path}</span>
				<button type="button" class="icon" aria-label={'Remove '+path} onclick={()=>p.toggle(path)}><X size={14}/></button>
			</div>
		{/each}
	</div>
</details>
