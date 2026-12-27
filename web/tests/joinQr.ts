// SPDX-License-Identifier: GPL-3.0-or-later
import {mount,tick,unmount} from 'svelte'
import Join from '../src/Join.svelte'
import {assert,wait,image,paste,camera,checkFiles} from './joinQr.fixture'

async function test(){
 const target=document.createElement('div')
 document.body.append(target)
 const click=(name:string)=>[...target.querySelectorAll('button')].find(b=>b.textContent?.includes(name))!.click()
 let reads=0,frames=0,valid=true
 const png=await image('image/png')
 await checkFiles(png)
 Object.defineProperty(navigator,'clipboard',{value:{read:async()=>{
  reads++
  return [{types:[png.type],getType:async()=>png}]
 }}})
 window.fetch=async(path,init)=>{
  const live=frames>=3
  const width=live?160:320
  const body=init?.body
  valid&&=path==='/api/client/join/qr?width='+width+'&height=160'
   &&init?.credentials==='same-origin'&&init.cache==='no-store'&&init.method==='POST'
   &&body instanceof Uint8Array&&body.length===width*160
   &&body[0]<8&&body[width-1]>247
  return new Response(null,{status:++frames===5?429:422})
 }
 const view=mount(Join,{target})
 await tick()
 assert(reads===0,'Read clipboard on open')
 const error=()=>wait(target,()=>!!target.querySelector('[role=alert]'))
 paste(png)
 paste(png)
 await error()
 assert(frames===1,'Duplicate submission')
 click('Paste')
 await tick()
 await error()
 assert(frames===2&&reads===1,'Clipboard')
 const data=new DataTransfer()
 data.items.add(await image('image/webp'))
 const input=target.querySelector('input')!
 input.files=data.files
 input.dispatchEvent(new Event('change',{bubbles:true}))
 await tick()
 await error()
 assert(frames===3,'File input')
 const stream=camera()
 click('Scan')
 await tick()
 await error()
 assert(frames===5&&valid&&!stream.active,'Camera retry or release')
 await unmount(view)
}
function finish(value:string){document.title=value;document.body.textContent=value}
test().then(()=>finish('PASS'),e=>finish('FAIL '+e))
