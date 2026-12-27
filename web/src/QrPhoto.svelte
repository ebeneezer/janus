<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
 import {onMount} from 'svelte'
 import {send} from './transport'
 let {finish}:{finish:(code?:string,message?:string)=>void}=$props()

 async function choose(signal:AbortSignal){
  try{
   const response=await send('/api/android/photo',{method:'POST',signal})
   const result:unknown=await response.json()
   if(signal.aborted)return
   if(response.ok&&result===null)return finish()
   if(response.ok&&typeof result==='string'&&result.trim())return finish(result)
   if(result&&typeof result==='object'&&'error' in result&&typeof result.error==='string'&&result.error)
    return finish('',result.error)
  }catch{ /* Do not display raw transport or JSON errors. */ }
  if(!signal.aborted)finish('','Could not read the photo. Try another image.')
 }
 onMount(()=>{
  const controller=new AbortController()
  void choose(controller.signal)
  return ()=>controller.abort()
 })
</script>
<small role="status">Waiting for a QR photo…</small>
