<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
 import {onDestroy} from 'svelte'
 import {Camera,Image,Clipboard} from '@lucide/svelte'
 import {JoinSession} from './joinSession.svelte'
 import {formats} from './joinImage'
 import './join.css'
 const join=new JoinSession()
 let video:HTMLVideoElement,file:HTMLInputElement
 onDestroy(join.cancel)
 function choose(){
  void join.start(file.files?.[0])
  file.value=''
 }
</script>
<svelte:window onpaste={e=>join.start(e.clipboardData?.files[0])} onpagehide={join.cancel}
 onkeydown={e=>{if(e.key==='Escape')join.cancel()}}/>
<svelte:document onvisibilitychange={()=>{if(document.hidden&&join.scanning)join.cancel()}}/>

<main class="join">
 <section>
  <h2><img src="/assets/janus-app-icon-256.png" alt="" width="36" height="36">Join a Hive</h2>
  <div class="pad stack">
   <video bind:this={video} hidden={!join.scanning} autoplay muted playsinline aria-label="Live camera"></video>
   {#if join.busy}
    <p role="status">{join.scanning?'Fit one QR code and its white border in the square.':'Reading invitation…'}</p>
    <button onclick={join.cancel}>Cancel</button>
   {:else}
    <p>Use a QR code from a trusted server or administrator. Janus joins the Hive automatically.</p>
    <button class="primary" onclick={()=>join.start(video)}><Camera size={18}/> Scan QR code and join</button>
    <input type="file" hidden bind:this={file} accept={formats.join(',')} onchange={choose}>
    <button onclick={()=>file.click()}><Image size={18}/> Choose QR image</button>
    <button onclick={()=>join.start('clipboard')}><Clipboard size={18}/> Paste QR image</button>
    <small>PNG, JPEG or WebP · Paste with Ctrl+V or ⌘V.</small>
   {/if}
   {#if join.error}<p role="alert">{join.error}</p>{/if}
  </div>
 </section>
</main>
