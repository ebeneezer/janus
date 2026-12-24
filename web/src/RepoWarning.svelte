<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
 import {onMount,type Snippet} from 'svelte'
 import './repoWarning.css'
 let {repo,reason,checked,children}:{repo:string,reason:string,checked?:number,children:Snippet}=$props()
 let icon:HTMLSpanElement,tip:HTMLSpanElement
 let hover=false,keyboard=false
 function position(){
  const r=icon.getBoundingClientRect()
  tip.style.left=Math.max(8,Math.min(r.left-12,innerWidth-tip.offsetWidth-8))+'px'
  tip.style.top=Math.max(8,r.bottom+tip.offsetHeight+16>innerHeight?r.top-tip.offsetHeight-8:r.bottom+8)+'px'
 }
 function update(){
  if(!hover&&!keyboard){tip.hidePopover();return}
  tip.showPopover()
  position()
 }
 onMount(()=>{
  const row=icon.closest('button')!
  const focus=()=>{keyboard=row.matches(':focus-visible');update()}
  const blur=()=>{keyboard=false;update()}
  row.addEventListener('focus',focus)
  row.addEventListener('blur',blur)
  return ()=>{row.removeEventListener('focus',focus);row.removeEventListener('blur',blur)}
 })
</script>
<svelte:window onkeydown={e=>{if(e.key==='Escape')tip.hidePopover()}} onresize={position}/>
<span class="repo-warning" role="presentation" bind:this={icon}
 onpointerenter={()=>{hover=true;update()}} onpointerleave={()=>{hover=false;update()}}>
 {@render children()}
 <span class="repo-tip" role="tooltip" popover="manual" bind:this={tip}>
  <b>{repo} · Catalog update delayed</b>
  <span>{reason}</span>
  <small>Recent changes may be missing. Retrying automatically. Use ↻ to check now.</small>
  {#if checked}<small>Last attempt · {new Date(checked).toLocaleString()}</small>{/if}
 </span>
</span>
