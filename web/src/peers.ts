// SPDX-License-Identifier: GPL-3.0-or-later
import {read} from './catalog'
import type {Repo} from './api'
export type Metrics={files:number,bytes:string,written:string|null,latest_ns:string|null}
type Inventory={managed?:string[],trash_days?:number,can_create?:boolean,backup?:string[],repositories:string[],borg_version:'1'|'2',metrics?:Record<string,Metrics>|null}
export async function inventory(name:string,signal?:AbortSignal){
 const data=await read<Inventory>({server:name,view:'repositories'},signal)
 const repos:Repo[]=data.repositories.map(r=>({
  name:r,trashDays:data.managed?.includes(r)?data.trash_days:undefined,server:name,backup:data.backup?.includes(r)??false,location:'',schema_version:1,metrics:data.metrics?.[r]
 }))
 return {repos,canCreate:data.can_create===true,series:data.borg_version}
}

import {ui,select} from './state.svelte'
import {tree} from './servers.svelte'
export function writable(server:string,name?:string){
 return ui.repos.some(r=>r.server===server&&r.name===name&&r.backup)
}

export function updateRepos(server:string,info:Awaited<ReturnType<typeof inventory>>){
 const host=tree.all.find(s=>s.name===server)
 if(host)host.canCreate=info.canCreate
 ui.repos=[...ui.repos.filter(r=>r.server!==server),...info.repos]
 if(ui.active===server&&ui.selected&&!info.repos.some(r=>r.name===ui.selected))select('')
}
