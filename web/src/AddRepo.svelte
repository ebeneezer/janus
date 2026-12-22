<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
 import {Plus,X} from '@lucide/svelte'
 import {tree} from './servers.svelte'
 import {ui} from './state.svelte'
 import {editing} from './editing.svelte'
 let {server,adding=$bindable()}:{server:string,adding:boolean}=$props()
 let hint=$derived(adding?'Cancel repository creation':'New repository')
</script>
{#if tree.all.some(h=>h.name===server&&h.canCreate)}
 <span class="spacer"></span>
 <button class="icon fold" title={hint} aria-label={hint} aria-expanded={adding}
  disabled={ui.busy||ui.loading||!!editing.current} onclick={()=>adding=!adding}>
  {#if adding}<X size={16}/>{:else}<Plus size={16}/>{/if}
 </button>
{/if}
<style>.fold{position:static}</style>
