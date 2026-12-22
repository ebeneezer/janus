// SPDX-License-Identifier: GPL-3.0-or-later
import {request} from './api'
import {ui,select} from './state.svelte'
import {inventory,updateRepos} from './peers'
import {tree} from './servers.svelte'
import {editing} from './editing.svelte'

export async function createRepo(server:string,name:string){
 const path='client/hosts/'+encodeURIComponent(server)+'/repositories'
 const result=await request<{name?:string,error?:string}>(path,'POST',{name},55000)
 if(result.error)throw Error(result.error)
 if(result.name!==name)throw Error('Check the repository list before retrying.')
 const current=await inventory(server)
 if(!current.repos.some(r=>r.name===name&&r.backup)){
  throw Error('Repository created. Reconnect to refresh the list.')
 }
 updateRepos(server,current)
 tree.saved++
 if(!editing.current&&(ui.active||tree.opened)===server)select(name,server,true)
}

export async function removeRepo(server:string,name:string,confirm:string,active:boolean){
 const path='client/hosts/'+encodeURIComponent(server)+'/repositories'
 const r=await request<{removed?:string,error?:string}>(path,'DELETE',{name,confirm},55000)
 if(r.error||r.removed!==name)throw Error(r.error||'Check the repository list.')
 ui.repos=ui.repos.filter(r=>r.name!==name||r.server!==server)
 if(active&&ui.active===server&&ui.selected===name)select('')
 tree.saved++
}
