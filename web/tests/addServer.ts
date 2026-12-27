// SPDX-License-Identifier: GPL-3.0-or-later
import {mount,tick,unmount} from 'svelte'
import AddServer from '../src/AddServer.svelte'
import {lost} from './lostReceipt'
import {assert,wait,image,paste} from './joinQr.fixture'

function closed(){
 let read=false
 const event=new ClipboardEvent('paste')
 Object.defineProperty(event,'clipboardData',{get(){read=true}})
 window.dispatchEvent(event)
 assert(!read,'Clipboard read while closed')
}

async function test(){
 const target=document.body
 const view=mount(AddServer,{target})
 await tick()
 const toggle=target.querySelector('button')!
 const png=await image('image/png')
 let frames=0,status=0,valid=true
 window.fetch=async(path,init)=>{
  frames++
  valid&&=path==='/api/client/servers/qr?width=320&height=160'
   &&init?.method==='POST'&&init.credentials==='same-origin'
   &&init.body instanceof Uint8Array&&init.body.length===320*160
  return new Response(null,{status})
 }
 closed()
 toggle.click()
 await tick()
 const cases=[
  [401,'expired'],[403,'expired'],[409,'enrolled'],[422,'border'],
  [429,'progress'],[503,'verify'],[200,'Could not add']
 ] as const
 for(const [code,message] of cases){
  status=code
  paste(png)
  paste(png)
  await tick()
  const role='alert'
  await wait(target,()=>!!target.querySelector('[role='+role+']')?.textContent?.includes(message))
 }
 assert(valid&&frames===cases.length,'Unexpected upload')
 await lost(target,png)
 closed()
 assert(toggle.ariaExpanded==='false','Not closed')
 await unmount(view)
}

test().then(()=>document.title='PASS',e=>document.title='FAIL '+e)
