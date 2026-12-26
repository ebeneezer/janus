// SPDX-License-Identifier: GPL-3.0-or-later
import {events} from "./events"
import {tree,type Server} from './servers.svelte'
import {ui} from './state.svelte'
import {inventory,updateRepos} from './peers'
import {loadDraft,sync} from './draftSync'

type Snapshot={exclusions?:typeof tree.exclusions,browsers?:typeof ui.browsers,names:string[],series:typeof tree.live}
export function observe(){
 const feed=events('/api/client/peers/events')
 let serial=0,timer=0
 async function apply({names,series}:Snapshot,id:number){
  while(ui.loading&&id===serial)await new Promise(r=>setTimeout(r,80))
  if(id!==serial)return
  tree.live=series
  if(tree.pending&&!series[tree.pending])tree.pending=''
  await Promise.all(names.map(async name=>{
   let host=tree.all.find(h=>h.name===name)
   if(!host){
    tree.all.push({name} as Server)
    host=tree.all.at(-1)!
   }
   const version=series[name]
   if(!version){host.borg_version=null;return}
   if(host.borg_version===version){sync(name);return}
   try{
    const info=await inventory(name)
    await loadDraft(name)
    if(id===serial&&info.series===version){updateRepos(name,info);sync(name)}
   }catch{ /* The next snapshot or manual refresh retries the inventory. */ }
  }))
 }
 feed.onmessage=(e:MessageEvent<string>)=>{
  clearTimeout(timer)
  timer=0
  const snapshot:Snapshot=JSON.parse(e.data)
  tree.exclusions=snapshot.exclusions??{}
  ui.browsers=snapshot.browsers??[]
  void apply(snapshot,++serial)
 }
 feed.onerror=()=>{
  ui.browsers=[]
  if(!timer)timer=window.setTimeout(()=>{serial++;tree.live={}},60000)
 }
 return ()=>{serial++;clearTimeout(timer);feed.close()}
}
