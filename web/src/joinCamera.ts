// SPDX-License-Identifier: GPL-3.0-or-later
import {submit} from './joinPixels'
import {JoinError,type QrRequest} from './joinUpload'

export async function scan(video:HTMLVideoElement,request:QrRequest){
 const {signal}=request
 const stream=await navigator.mediaDevices.getUserMedia({
  audio:false,video:{facingMode:{ideal:'environment'},width:{ideal:1920},height:{ideal:1080}}
 })
 const stop=()=>{
  stream.getTracks().forEach(track=>track.stop())
  if(video.srcObject===stream)video.srcObject=null
 }
 try{
  signal.throwIfAborted()
  if(document.hidden)throw Error()
  signal.addEventListener('abort',stop,{once:true})
  video.srcObject=stream
  await video.play()
  const canvas=document.createElement('canvas')
  while(!signal.aborted&&!document.hidden&&stream.active){
   if(video.readyState>=2&&await submit(canvas,video,request))return
   await new Promise(resolve=>setTimeout(resolve,250))
  }
  throw new JoinError('Camera stopped. Try again or choose a QR image.')
 }finally{
  signal.removeEventListener('abort',stop)
  stop()
 }
}
