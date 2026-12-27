<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
 import {onDestroy} from 'svelte'
 import {Camera,Image,Clipboard} from '@lucide/svelte'
 import {JoinSession,type Source} from './joinSession.svelte'
 import {formats} from './joinImage'
 import './join.css'
 let {added}:{added?:(name:string)=>void}=$props()
 const join=new JoinSession()
 let video:HTMLVideoElement,file=$state<HTMLInputElement>()
 onDestroy(join.cancel)
 function start(source:Source){void join.start(source,added)}
 function choose(){
  if(!file)return
  const image=file.files?.[0]
  file.value=''
  start(image)
 }
 function paste(e:ClipboardEvent){
  const image=e.clipboardData?.files[0]
  if(!added||image&&!(e.target instanceof HTMLInputElement))start(image)
 }
</script>
<svelte:window onpaste={paste} onpagehide={join.cancel}
 onkeydown={e=>{if(e.key==='Escape')join.cancel()}}/>
<svelte:document onvisibilitychange={()=>{if(document.hidden&&join.scanning)join.cancel()}}/>

<video bind:this={video} hidden={!join.scanning} autoplay muted playsinline aria-label="Live camera"></video>
{#if join.busy}
 <p role="status">{join.scanning?'Fit one QR code and its white border in the square.':added?'Adding server…':'Reading invitation…'}</p>
 <button onclick={join.cancel}>Cancel</button>
{:else}
 {#if !added}<p>Use a QR code from a trusted server or administrator. Janus joins the Hive automatically.</p>{/if}
 <button class="primary" onclick={()=>start(video)}><Camera size={18}/>{added?'Scan QR code':'Scan QR code and join'}</button>
 <input type="file" hidden bind:this={file} accept={formats.join(',')} onchange={choose}>
 <button onclick={()=>file?.click()}><Image size={18}/> Choose QR image</button>
 <button onclick={()=>start('clipboard')}><Clipboard size={18}/> Paste QR image</button>
 <small>PNG, JPEG or WebP · Paste with Ctrl+V or ⌘V.</small>
{/if}
{#if join.error}<p role="alert">{join.error}</p>{/if}
