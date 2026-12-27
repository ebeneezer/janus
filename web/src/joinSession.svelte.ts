// SPDX-License-Identifier: GPL-3.0-or-later
import {scan} from './joinCamera'
import {clipboard,photo} from './joinImage'
import {JoinError} from './joinUpload'

export type Source=HTMLVideoElement|Blob|'clipboard'|undefined

export class JoinSession {
 status=$state('')
 scanning=$state(false)
 error=$state('')
 private current?:AbortController

 cancel=()=>{
  this.current?.abort()
  this.current=undefined
  this.status=''
  this.scanning=false
 }

 async start(source:Source,added?:(name:string)=>void){
  if(this.status||document.hidden)return
  const controller=this.current=new AbortController()
  const {signal}=controller
  const request={signal,add:!!added,name:'',sending:()=>{
   if(!this.scanning&&!added)this.status='Joining the Hive…'
  }}
  this.status=added?'Adding server…':'Reading QR image…'
  this.error=''
  try{
   if(source==='clipboard')source=await clipboard()
   signal.throwIfAborted()
   if(source instanceof HTMLVideoElement){
    this.scanning=true
    this.status=added?'Fit the QR code and white border inside.':
     'Fit the QR code and white border inside to join the Hive.'
    await scan(source,request)
   }else await photo(source,request)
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
