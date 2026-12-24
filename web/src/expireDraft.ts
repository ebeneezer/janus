// SPDX-License-Identifier: GPL-3.0-or-later
import {marks} from './catalog'
import {drafts,keysFor} from './drafts.svelte'
import {ui} from './state.svelte'
import {tree} from './servers.svelte'
import {editing} from './editing.svelte'
import type {Repo} from './api'
import {discard} from './draftSync'

export function expireDraft(server:string,repos:Repo[]){
 const keys=keysFor(server)
 const stale=keys.some(k=>{
  const [,repo,saved]=JSON.parse(k)
  const now=repos.find(r=>r.name===repo&&r.server===server)?.metrics?.generation
  return now&&/^[1-9]\d*$/.test(saved)&&/^[1-9]\d*$/.test(now)&&BigInt(now)>BigInt(saved)
 })
 if(!stale)return
 discard(server)
 for(const k of keys)marks.delete(k)
 for(const id of Object.keys(drafts))if(JSON.parse(id)[0]===server)delete drafts[id]
 if((ui.active||tree.opened)===server&&!editing.current){
  tree.pending=''
  ui.revision++
 }
}
