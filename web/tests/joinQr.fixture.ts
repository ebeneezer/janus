// SPDX-License-Identifier: GPL-3.0-or-later
import {checkHeader} from "../src/joinSize"
export function assert(condition:boolean,message:string){
 if(!condition)throw Error(message)
}

export function wait(target:Element,test:()=>boolean){
 return new Promise<void>((resolve,reject)=>{
  const observer=new MutationObserver(check)
  const timer=setTimeout(()=>{
   observer.disconnect()
   reject(Error('Timeout '+target.textContent))
  },5000)
  function check(){
   if(!test())return
   clearTimeout(timer)
   observer.disconnect()
   resolve()
  }
  observer.observe(target,{childList:true,subtree:true,characterData:true,attributes:true})
  check()
 })
}

export const canvas=document.createElement('canvas')
canvas.width=320
canvas.height=160
const context=canvas.getContext('2d')!
context.fillStyle='black'
context.fillRect(0,0,160,160)

export async function image(type:string){
 const blob=await new Promise<Blob>((resolve,reject)=>
  canvas.toBlob(value=>value?resolve(value):reject(Error('Failed to encode')),type))
 return new File([blob],'test',{type:blob.type})
}

export function paste(file:File){
 const clipboardData=new DataTransfer()
 clipboardData.items.add(file)
 window.dispatchEvent(new ClipboardEvent('paste',{clipboardData}))
}

export function camera(){
 const stream=canvas.captureStream(5)
 context.fillStyle="white"
 context.fillRect(160,0,160,160)
 Object.defineProperty(navigator,'mediaDevices',{value:{getUserMedia:async()=>stream}})
 return stream
}

export async function checkFiles(png:File){
 await checkHeader(await image('image/jpeg'))
 const data=await png.arrayBuffer()
 new DataView(data).setUint32(16,65536)
 const large=new Blob([data],{type:'image/png'})
 const rejected=await checkHeader(large).then(()=>false,()=>true)
 assert(rejected,'Oversized image accepted')
}
