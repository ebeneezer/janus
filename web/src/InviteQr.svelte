<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
 import {encode} from 'uqr'
 let {key,close}:{key:string,close:()=>void}=$props()
 let qr=$derived.by(()=>{
  try{
   const {size,data}=encode(key,{border:4,ecc:'M'})
   const path=data.map((row,y)=>row.map((dark,x)=>dark?`M${x} ${y}h1v1h-1z`:'').join('')).join('')
   return {size,path}
  }catch{return null}
 })
</script>
{#if qr}
 <svg xmlns="http://www.w3.org/2000/svg" width={qr.size*5} height={qr.size*5}
  role="img" aria-label="Invitation QR code" viewBox={`0 0 ${qr.size} ${qr.size}`} shape-rendering="crispEdges">
  <rect width="100%" height="100%" fill="white"/>
  <path fill="black" d={qr.path}/>
 </svg>
{:else}
 <p role="alert">QR code unavailable. Copy the invitation key instead.</p>
{/if}
<div class="stack">
 <div class="line">
  <h3 id="invitation">Janus Hive invitation</h3>
  <button type="button" onclick={close}>Close</button>
 </div>
 <div>
  <strong>Single use · Valid for 10 minutes</strong>
  <p>Membership grants full access to the Hive.</p>
 </div>
 {#if qr}<p>Photograph the code, then tap <strong>Choose QR photo</strong> in Janus on Android and select the photo.</p>{/if}
 <label>
  {qr?'Or paste':'Paste'} the invitation key into Join a Hive.
  <input type="text" readonly autocomplete="off" spellcheck={false} value={key} aria-label="Invitation key"
   onclick={e=>e.currentTarget.select()} onfocus={e=>e.currentTarget.select()}/>
 </label>
</div>
<style>
 svg{display:block;width:100%;height:auto;justify-self:center;forced-color-adjust:none}
 @media(max-aspect-ratio:6/5){svg{max-width:max(220px,96dvh - 320px)}}
 .stack{min-width:0;gap:10px}
 .line{justify-content:space-between}
</style>
