// SPDX-License-Identifier: GPL-3.0-or-later
import {assert,wait} from './joinQr.fixture'
import {tree,type Server} from '../src/servers.svelte'
import {tick} from 'svelte'

export async function lost(target:Element,png:File){
 let posts=0,checks=0,id=''
 const row=(name:string)=>({name} as Server)
 window.fetch=async(path,init)=>{
  const ref=new Headers(init?.headers).get('Janus-Import')
  if(!ref||!/^[a-f0-9]{32}$/.test(ref))throw Error('Missing import ID')
  if(init?.method==='POST'){
   posts++
   id=ref
   tree.all.push(row('parallel'))
   throw new TypeError('Response dropped')
  }
  if(path!=='/api/client/servers/qr'||ref!==id||init?.body)throw Error('Wrong status request')
  return ++checks===1?new Response(null,{status:202}):Response.json('hive')
 }
 const files=new DataTransfer()
 files.items.add(png)
 const input=target.querySelector('input[type=file]') as HTMLInputElement
 input.files=files.files
 input.dispatchEvent(new Event('change',{bubbles:true}))
 const status=()=>target.querySelector('[role=status]')?.textContent??''
 await wait(target,()=>status().includes('QR code accepted'))
 const toggle=target.querySelector('button')!
 assert(status().includes('hive')&&status().includes('will appear')&&toggle.disabled,'Wrong confirmation')
 assert(posts===1&&checks===2,'Replayed or missed status lookup')
 tree.all.push(row('hive'))
 await tick()
 assert(status().includes('is in Servers')&&!toggle.disabled,'Missing registered server')
}
