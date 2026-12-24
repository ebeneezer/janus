// SPDX-License-Identifier: GPL-3.0-or-later
import {request} from './api'
import {tree,type Server} from './servers.svelte'
import {ui} from './state.svelte'
import {inventory} from './peers'
import {loadDraft} from './draftSync'

const delay=(ms:number)=>new Promise(resolve=>setTimeout(resolve,ms))

// Merge only new hosts. A full workspace refresh can reset an active editor.
async function merge(names:string[]){
 const known=(name:string)=>tree.all.some(h=>h.name===name)
 await Promise.all(names.map(async name=>{
  if(known(name))return
  const host={name} as Server
  tree.all.push(host)
  try{
   const info=await inventory(name)
   await loadDraft(name)
   if(!tree.all.some(h=>h.name===name&&!h.borg_version))return
   Object.assign(host,{borg_version:info.series,canCreate:info.canCreate})
   tree.all=tree.all.map(h=>h.name===name?host:h)
   ui.repos=[...ui.repos.filter(r=>r.server!==name),...info.repos]
  }catch{ /* Keep the server visible when its inventory is unavailable. */ }
 }))
}

export function observe(){
 let active=true
 async function listen(){
  let after=0
  while(active){
   try{
    const next=await request<number>('client/peers/changes?after='+after,'GET',undefined,22000)
    if(!Number.isSafeInteger(next)||next<1)throw Error()
    if(next===after)continue
    while(active&&ui.loading)await delay(100)
    if(active)await merge(await request<string[]>('client/peers'))
    after=next
   }catch{
    after=0
    await delay(1500)
   }
  }
 }
 void listen()
 return ()=>{active=false}
}
