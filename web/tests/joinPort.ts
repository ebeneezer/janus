// SPDX-License-Identifier: GPL-3.0-or-later
import {mount,unmount} from 'svelte'

type Call={path?:string,method?:string,body?:string,binary?:boolean,id:number}
export async function setup(settings=false){
 Object.defineProperty(window,'origin',{value:'https://appassets.androidplatform.net'})
 const {default:View}=await (settings?import('../src/Settings.svelte'):import('../src/Join.svelte'))
 const {ui}=await import('../src/state.svelte')
 const {port1,port2}=new MessageChannel()
 window.dispatchEvent(new MessageEvent('message',{data:'test',ports:[port1]}))
 ui.client={android:true,profile:'client',version:'test',host:'Phone'}
 ui.loading=false
 const calls=new ReadableStream<Call>({
  start(queue){port2.onmessage=e=>queue.enqueue(JSON.parse(e.data))}
 }).getReader()
 ui.settings=settings
 const component=mount(View,{target:document.body})
 async function read(){
  const timer=setTimeout(()=>calls.cancel(),3000)
  const {value}=await calls.read()
  clearTimeout(timer)
  if(!value)throw Error('Missing request')
  return value
 }
 async function expect(path:string,method='POST',body?:string){
  const call=await read()
  if(call.path!=='/api/'+path||call.method!==method||call.body!==body||call.binary)
   throw Error('Wrong request for '+path)
  return reply(call.id)
 }
 function reply(id:number){
  return (value:unknown,status=200)=>new Promise<void>(done=>{
   port1.addEventListener('message',()=>setTimeout(done,0),{once:true})
   port2.postMessage(JSON.stringify([id,status,JSON.stringify(value)]))
  })
 }
 async function close(){
  const request=await read()
  await unmount(component)
  const cancel=await read()
  if(request.path!=='/api/android/photo'||cancel.id!==request.id||cancel.path)
   throw Error('Missing cancellation on unmount')
 }
 return {close,expect,ui,read,reply}
}
