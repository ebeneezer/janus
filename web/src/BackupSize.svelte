<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
 let {paths}:{paths:string}=$props()
 let total=$state('')
 import {amount} from './amounts'
 $effect(()=>{
  const list=paths.split('\n').filter(Boolean)
  if(!list.length){total='';return}
  total='Calculating…'
  const ac=new AbortController()
  const timer=setTimeout(async()=>{
   try{
    const r=await fetch('/api/client/backup-size',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify(list),signal:ac.signal})
    if(!r.ok)throw Error()
    const bytes=await r.json()
    if(!ac.signal.aborted)total=amount(bytes)
   }catch{if(!ac.signal.aborted)total='Unavailable · check source paths and permissions'}
  },400)
  return ()=>{clearTimeout(timer);ac.abort()}
 })
</script>
{#if total}<small aria-live="polite" title="Before compression and deduplication">Backup size · <b>{total}</b></small>{/if}
