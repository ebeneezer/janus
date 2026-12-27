// SPDX-License-Identifier: GPL-3.0-or-later
import {permission} from './joinConsent.svelte'
import {scan} from './joinCamera'
import {clipboard,photo} from './joinImage'
import {JoinError} from './joinUpload'

export type Source=HTMLVideoElement|Blob|'clipboard'|undefined

export class JoinSession {
 busy=$state(false)
 scanning=$state(false)
 error=$state('')
 private current?:AbortController

 cancel=()=>{
  this.current?.abort()
  this.current=undefined
  this.busy=this.scanning=false
 }

 async start(source:Source,added?:(name:string)=>void){
  if(this.busy||document.hidden)return
  const controller=this.current=new AbortController()
  const {signal}=controller
  const request={signal,add:!!added,name:'',proof:''}
  this.busy=true
  this.error=''
  try{
   if(source==='clipboard')source=await clipboard()
   signal.throwIfAborted()
   if(!added){
    const proof=await permission(signal).catch(()=>null)
    if(proof===null)throw new JoinError('Confirmation unavailable or timed out. Select the invitation again.')
    request.proof=proof
    signal.throwIfAborted()
   }
   this.scanning=source instanceof HTMLVideoElement
   if(source instanceof HTMLVideoElement)await scan(source,request)
   else{
    const blob=source
    signal.throwIfAborted()
    await photo(blob,request)
   }
   if(signal.aborted)return
   if(added){this.cancel();added(request.name)}
   else location.reload()
  }catch(error){
   if(signal.aborted)return
   this.error=error instanceof JoinError?error.message:this.scanning?
    'Camera unavailable. Allow access or choose an image.':
    'Cannot read this image. Try a smaller photo or screenshot.'
   this.cancel()
  }
 }
}
