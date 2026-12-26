// SPDX-License-Identifier: GPL-3.0-or-later
// Only the signed local document receives a port from Android, once, after load.
export const embedded=window.origin==='https://appassets.androidplatform.net'

type Reply=(status:number,data:string)=>void
export class Channel {
 private next=0
 private replies=new Map<number,Reply>()
 constructor(private port:MessagePort){
  port.onmessage=e=>{
   const [id,status,data]:[number,number,string]=JSON.parse(e.data)
   const reply=this.replies.get(id)
   if(status!==1)this.replies.delete(id)
   reply?.(status,data)
  }
 }
 start(input:object,reply:Reply){
  const id=++this.next
  this.port.postMessage(JSON.stringify({...input,id}))
  this.replies.set(id,reply)
  return ()=>{
   if(this.replies.delete(id))this.port.postMessage(JSON.stringify({id}))
  }
 }
}

export function handshake(nonce?:string){
 return new Promise<Channel>(resolve=>{
  if(!nonce)return
  function accept(e:MessageEvent){
   if(e.data!==nonce||e.ports.length!==1)return
   window.removeEventListener('message',accept)
   resolve(new Channel(e.ports[0]))
  }
  window.addEventListener('message',accept)
 })
}
export const ready=handshake(embedded?document.querySelector<HTMLScriptElement>('script[nonce]')?.nonce:undefined)
