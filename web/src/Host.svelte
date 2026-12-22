<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
	import {Check,Server} from '@lucide/svelte'
	import {ui} from './state.svelte'
	import {tree, save,type Server as Spec} from './servers.svelte'
	let draft=$state<Spec>({...tree.all.find(s=>s.name===tree.editing)||
		{schema_version:1,name:'',host:'',port:22,borg_version:'1'}})
</script>
<h2><Server size={17}/>{tree.editing?'Borg host settings':'Add Borg host'}</h2>
<form onsubmit={e=>{e.preventDefault();void save(draft)}} oninput={()=>ui.message=''}>
	<fieldset class="pad stack" disabled={ui.busy||!ui.online}>
		<label>Host name<input required placeholder="backup" pattern="[a-zA-Z0-9_][a-zA-Z0-9._\-]*"
			disabled={!!tree.editing} maxlength="128" bind:value={draft.name}/></label>
		<label>Address<input required maxlength="253" placeholder="backup.example.org" bind:value={draft.host}/></label>
		<label>SSH port<input type="number" required min="1" max="65535" bind:value={draft.port}/></label>
		<label>Borg version<select bind:value={draft.borg_version}>
			<option value="1">Borg 1.4</option><option value="2">Borg 2.x</option>
		</select></label>
		<small>The version applies to every repository on this host. Changing it does not convert archives or rewrite saved URLs.</small>
		<div class="line"><span class="spacer"></span><button class="primary"><Check size={16}/>Save host</button></div>
		{#if ui.message}<small role="status">{ui.message}</small>{/if}
	</fieldset>
</form>
