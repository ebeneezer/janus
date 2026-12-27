// SPDX-License-Identifier: GPL-3.0-or-later
import {ui} from './state.svelte'
import {panes} from './panes.svelte'
import {tree,type Server} from './servers.svelte'
import {request} from './api'

export const notice=$state({name:''})
export function listed(){
 return tree.all.some(server=>server.name===notice.name)
}
export function added(name:string){
 notice.name=name
 panes.left=false
 ui.settings=false
 void verify(name)
}

// The event stream can reconnect later than the HTTP response. Only publish
// names verified by this client. Preserve the active selection and drafts.
async function verify(name:string){
 for(const delay of [2000,3000,5000,10000,15000]){
  await new Promise(resolve=>setTimeout(resolve,delay))
  if(name!==notice.name||listed())return
  const names=await request<string[]>('client/peers','GET',undefined,5000).catch(():string[]=>[])
  if(name!==notice.name||listed())return
  if(names.includes(name)){
   tree.all.push({name} as Server)
   return
  }
 }
}
