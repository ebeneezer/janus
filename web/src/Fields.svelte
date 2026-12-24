<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
	import {tree} from './servers.svelte'
	import type {Repo} from './api'
	let {draft=$bindable(),locked}:{draft:Repo,locked:boolean}=$props()
</script>
<p>Save a Borg repository connection on this client. Archive indexing is not connected yet.</p>
<label>Borg host
	<select bind:value={draft.server}>
		<option value={undefined}>From repository URL</option>
		{#each tree.all as h}<option disabled={tree.remote&&!tree.live[h.name]} value={h.name}>{h.name}</option>{/each}
	</select>
</label>
<label>Repository name
	<input required maxlength="128" pattern="[a-zA-Z0-9_][a-zA-Z0-9._\-]*"
		placeholder="nightly-backups" title="Letters, numbers, dots, underscores and hyphens"
		bind:value={draft.name} disabled={locked}/>
</label>
<label>Location
	<input required type="url" maxlength="2048" placeholder="ssh://borg@host/path" bind:value={draft.location}/>
	<small>Use a local file URL or a remote Borg, SSH or SFTP address.</small>
</label>
<label>Display label <small>Optional</small>
	<input maxlength="256" placeholder="A friendly name" bind:value={draft.label}/>
</label>
<details open={!!draft.secret_ref||!!draft.notes}>
	<summary>Credential reference and notes</summary>
	<label>Credential reference
		<input maxlength="128" autocomplete="off" placeholder="Reference only, never a password" bind:value={draft.secret_ref}/>
	</label>
	<label>Notes<textarea rows="2" maxlength="4096" bind:value={draft.notes}></textarea></label>
</details>
