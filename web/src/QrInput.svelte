<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
 import {Camera,Image} from '@lucide/svelte'
 import Scanner from './Scanner.svelte'
 import QrPhoto from './QrPhoto.svelte'
 let {mode=$bindable(''),error=$bindable(''),label='Scan QR code',reset,submit}:{
  mode:string,error:string,label?:string,reset:()=>void,submit:(code:string)=>Promise<void>
 }=$props()
 let disabled=$derived(!!mode)
 function read(source:'scan'|'photo'){
  if(disabled)return
  reset()
  error=''
  mode=source
 }
 function finish(code='',message=''){
  mode=''
  error=message
  if(code)void submit(code)
 }
</script>

<button type="button" class="new" {disabled} onclick={()=>read('scan')}>
 <Camera size={19}/> {label}
</button>
<button type="button" {disabled} onclick={()=>read('photo')}>
 <Image size={19}/> Choose QR photo
</button>
{#if mode==='scan'}<Scanner {label} {finish}/>{:else if mode==='photo'}<QrPhoto {finish}/>{/if}
