<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
 import {encode} from 'uqr'
 import {inviteBytes} from './inviteBytes'
 let {ticket,fraction}:{ticket:string,fraction:number}=$props()
 let qr=$derived.by(()=>{
  try{
   const {size,data}=encode(inviteBytes(ticket),{border:4,ecc:'M'})
   const path=data.map((row,y)=>row.map((v,x)=>v?`M${x} ${y}h1v1h-1z`:'').join('')).join('')
   return {size,path}
  }catch{return null}
 })
</script>
{#if qr}
 <div class="symbol">
  <svg viewBox={`0 0 ${qr.size} ${qr.size}`} role="img" aria-label="Invitation QR code">
   <rect width="100%" height="100%" fill="white"/>
   <path fill="black" shape-rendering="crispEdges" d={qr.path}/>
  </svg>
  <svg class="frame" viewBox="0 0 100 100" aria-hidden="true">
   <path d="M50 0H96Q100 0 100 4V96Q100 100 96 100H4Q0 100 0 96V4Q0 0 4 0Z"
    pathLength="1" stroke-dasharray={`${fraction} 1`}/>
  </svg>
 </div>
{:else}
 <p role="alert">Could not create the QR code.</p>
{/if}
<style>
 .symbol{position:relative;width:100%;max-width:320px;margin:5px auto;forced-color-adjust:none}
 svg{display:block;width:100%}
 .frame{position:absolute;inset:-3px;width:calc(100% + 6px);overflow:visible;pointer-events:none}
 .frame path{fill:none;stroke:var(--accent);stroke-width:1.4;stroke-linecap:round}
 @media(prefers-reduced-motion:no-preference){
  .frame path{transition:stroke-dasharray 1s linear}
 }
</style>
