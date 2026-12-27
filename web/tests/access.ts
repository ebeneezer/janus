// SPDX-License-Identifier: GPL-3.0-or-later
import {mount,tick,unmount} from 'svelte'
import Pair from '../src/Pair.svelte'

export async function access(){
 const target=document.createElement('div')
 document.body.append(target)
 const previous=window.fetch
 let attempts=0
 const offer={first:true,recovery:false,connect:async()=>{attempts++;return 401}}
 const first=mount(Pair,{target,props:{offer}})
 await tick()
 await new Promise(resolve=>setTimeout(resolve,0))
 if(attempts!==1||target.querySelector("button")||!target.querySelector("[role=alert]"))
  throw Error("Expected one automatic first access without approval")
 await unmount(first)
 const form=mount(Pair,{target})
 try{
  await tick()
  const check=(required:string[])=>{
   const text=target.textContent??''
   if(/Android/i.test(text)||required.some(word=>!text.includes(word)))
    throw Error('Incorrect access guidance '+required.join(', '))
  }
  check(['First browser','private page','recovery link','Request access'])
  let requests=0
  window.fetch=async path=>{
   if(path!=='/api/client/browser/request')throw Error('Unexpected request')
   if(++requests===1)return new Response(null,{status:409})
   return Response.json({code:'123456',client:'Office',peer:'::1',token:'test'})
  }
  const button=target.querySelector('button')!
  const clickUntil=(selector:string)=>new Promise<void>(resolve=>{
   const observer=new MutationObserver(()=>{
    if(!target.querySelector(selector))return
    observer.disconnect()
    resolve()
   })
   observer.observe(target,{childList:true,subtree:true})
   button.click()
  })
  await clickUntil('[role=alert]')
  check(['installer','recovery link'])
  await clickUntil('h3')
  check(['Office','123456','Client settings','recovery link'])
 }finally{
  await unmount(form)
  window.fetch=previous
  target.remove()
 }
}
