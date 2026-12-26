// SPDX-License-Identifier: GPL-3.0-or-later
import {send} from "./transport"
import {frame} from './scanFrame'

const path='/api/android/invitation'
export async function scan(video:HTMLVideoElement,signal:AbortSignal){
 const permission=await send(path,{method:'PUT',signal})
 if(!permission.ok)throw Error()
 if(!await permission.json())throw new DOMException('Camera','NotAllowedError')
 signal.throwIfAborted()
 if(document.hidden)throw Error()
 const stream=await navigator.mediaDevices.getUserMedia({
  audio:false,video:{facingMode:{ideal:'environment'},width:{ideal:1920},height:{ideal:1080}}
 })
 const stop=()=>stream.getTracks().forEach(t=>t.stop())
 try{
  signal.throwIfAborted()
  signal.addEventListener('abort',stop,{once:true})
  video.srcObject=stream
  await video.play()
  const canvas=document.createElement('canvas')
  while(!signal.aborted&&!document.hidden&&stream.active){
   if(video.readyState>=2){
    const pixels=frame(canvas,video)
    const response=await send(path,{method:'POST',body:pixels,
     signal:AbortSignal.any([signal,AbortSignal.timeout(10000)])})
    if(!response.ok)throw Error()
    const key:unknown=await response.json()
    if(typeof key==='string'&&key&&!document.hidden)return key
   }
   await new Promise(resolve=>setTimeout(resolve,100))
  }
  throw Error()
 }finally{
  signal.removeEventListener('abort',stop)
  stop()
  video.srcObject=null
 }
}
