// SPDX-License-Identifier: GPL-3.0-or-later
import {embedded,ready,type Channel} from './mobilePort'

function encode(data:Uint8Array){
 let bytes=''
 for(let i=0;i<data.length;i+=16384)
  bytes+=String.fromCharCode(...data.subarray(i,i+16384))
 return btoa(bytes)
}

export function local(channel:Promise<Channel>,path:string,init:RequestInit){
 const {signal,method,body}=init
 return new Promise<Response>((resolve,reject)=>{
  signal?.throwIfAborted()
  const binary=body instanceof Uint8Array
  const request={path,method,binary,body:binary?encode(body):body}
  let cancel:(()=>void)|undefined
  channel.then(port=>{
   if(signal?.aborted)return
   cancel=port.start(request,(status,text)=>{
    signal?.removeEventListener('abort',abort)
    if(!status)reject(Error('Channel closed'))
    else resolve(new Response(status===204?null:text,{status}))
   })
  }).catch(reject)
  function abort(){
   cancel?.()
   reject(signal?.reason)
  }
  signal?.addEventListener('abort',abort,{once:true})
 })
}

export async function send(path:string,init:RequestInit){
 if(!embedded)return window.fetch(path,init)
 return local(ready,path,init)
}
