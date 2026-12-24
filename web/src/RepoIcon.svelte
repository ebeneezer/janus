<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
 import {Database,TriangleAlert} from '@lucide/svelte'
 import RepoWarning from './RepoWarning.svelte'
 import {progress,details} from './indexing.svelte'
 let {server,repo,size=17}:{server:string,repo:string,size?:number}=$props()
 let row=$derived(progress.server===server?progress.info?.repositories[repo]:undefined)
 let recent=$state(false)
 let checked=$derived(row?.checked_ms)
 let ready=$derived(row?.stage==='ready')
 let key='',previous:number|undefined
 $effect(()=>{
  const id=JSON.stringify([server,repo])
  const changed=id===key&&previous!==undefined&&checked!==previous
  key=id
  previous=checked
  recent=changed&&ready
  if(changed&&ready){
   const timer=setTimeout(()=>recent=false,2600)
   return ()=>clearTimeout(timer)
  }
 })
 let busy=$derived(row?.stage==='checking'||ready&&recent)
</script>
<span class={{busy}} title={row?.stage==="retry"?"":details(row)} role="img" aria-label={details(row)||'Repository'}>
 {#if row?.stage==='retry'}
  <RepoWarning {repo} reason={details(row)} checked={row.checked_ms}>
   <TriangleAlert {size} color="var(--danger)"/>
  </RepoWarning>
 {:else}
  <Database {size}/>
 {/if}
</span>
<style>
 span{display:inline-flex;flex:none}
 .busy{color:light-dark(#168545,#5ee692)}
 @media(prefers-reduced-motion:no-preference){
  .busy{animation:pulse 2.6s ease-in-out infinite}
 }
 @keyframes pulse{
  0%,100%{opacity:1;filter:drop-shadow(0 0 3px color-mix(in srgb,currentColor 50%,transparent))}
  50%{opacity:.5;filter:drop-shadow(0 0 0 transparent)}
 }
</style>
