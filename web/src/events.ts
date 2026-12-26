// SPDX-License-Identifier: GPL-3.0-or-later
import {embedded,ready,type Channel} from './mobilePort'

type Feed={
 onmessage:((event:MessageEvent<string>)=>void)|null
 onerror:(()=>void)|null
 close:()=>void
}

// Reopen a completed stream on the same port, like EventSource on reconnect.
export function localEvents(port:Promise<Channel>,path:string):Feed{
 let closed=false,timer=0,cancel:(()=>void)|undefined
 const feed:Feed={
  onmessage:null,onerror:null,
  close(){
   closed=true
   clearTimeout(timer)
   cancel?.()
  }
 }
 async function subscribe(){
  const channel=await port
  if(closed)return
  cancel=channel.start({path},(status,data)=>{
   if(status===1){
    feed.onmessage?.(new MessageEvent('message',{data}))
    return
   }
   if(status===0)timer=window.setTimeout(subscribe,3000)
   feed.onerror?.()
  })
 }
 void subscribe()
 return feed
}

export function events(path:string){
 return embedded?localEvents(ready,path):new EventSource(path)
}
