<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script module lang="ts">
 import {createContext} from 'svelte'
 const [target,bindTarget]=createContext<()=>{server:string,repo:string}>()
 export {bindTarget}
</script>
<script lang="ts">
 import {send} from "./transport"
 import {amount} from './amounts'
 let {paths}:{paths:string}=$props()
 const destination=target()
 let total=$state('')
 $effect(()=>{
  const list=paths.split('\n').filter(Boolean)
  if(!list.length){total='';return}
  const query=new URLSearchParams(destination())
  const ac=new AbortController()
  let blocked=""
  async function read(paths:string[],suffix=''){
   const r=await send('/api/client/backup-size'+suffix,{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify(paths),signal:ac.signal})
   if(!r.ok)throw Error(r.status>=500&&suffix?'Catalog unavailable':'Unavailable · check source paths and permissions')
   const count=r.headers.get("x-janus-unsupported")
   if(count&&count!=="0")blocked=" · Backup blocked by "+count+" unsupported "+(count==="1"?"entry":"entries")
   return r.json()
  }
  total='Calculating…'
  async function preview(){
   const {bytes,missing}=await read(list,'/catalog?'+query)
   if(ac.signal.aborted)return
   const indexed=BigInt(bytes??0)
   const hint=bytes==null?'':' · Catalog estimate'
   let n=indexed
   if(missing.length){
    if(hint)total=amount(n)+hint+' + calculating…'
    n+=BigInt(await read(missing))
   }
   if(!ac.signal.aborted)total=amount(n)+hint+blocked
  }
  preview().catch(e=>{if(!ac.signal.aborted)total=e.message})
  return ()=>ac.abort()
 })
</script>
{#if total}<small aria-live="polite" title="Before compression and deduplication">Backup size · <b>{total}</b></small>{/if}
