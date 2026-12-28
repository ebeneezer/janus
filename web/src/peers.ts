// SPDX-License-Identifier: GPL-3.0-or-later
import {read} from './catalog'
import type {Repo} from './api'
import {expireDraft} from "./expireDraft"
export type Metrics={generation?:string,files:number,bytes:string,written:string|null,latest_ns:string|null}
type Inventory={erase?:Record<string,string>,trash_days?:number,can_create?:boolean,can_backup?:boolean,repositories:string[],borg_version:'1'|'2'|null,metrics?:Record<string,Metrics>|null}
export async function inventory(name:string,signal?:AbortSignal){
 const data=await read<Inventory>({server:name,view:'repositories'},signal)
 const repos:Repo[]=data.repositories.map(r=>({
  name:r,erase:Object.hasOwn(data.erase??{},r)?data.erase?.[r]:undefined,trashDays:data.trash_days,server:name,location:'',schema_version:1,metrics:data.metrics?.[r]
 }))
 return {repos,canCreate:data.can_create===true,canBackup:data.can_backup??!!data.borg_version,series:data.borg_version}
}

import {ui,select} from './state.svelte'
import {tree} from './servers.svelte'
export function supportsBackup(server:string){
 return !!tree.live[server]&&tree.all.some(s=>s.name===server&&s.canBackup)
}

export function updateRepos(server:string,info:Awaited<ReturnType<typeof inventory>>){
 expireDraft(server,info.repos)
 const host=tree.all.find(s=>s.name===server)
 if(host){host.canCreate=info.canCreate;host.canBackup=info.canBackup;host.borg_version=info.series}
 ui.repos=[...ui.repos.filter(r=>r.server!==server),...info.repos]
 if(ui.active===server&&ui.selected&&!info.repos.some(r=>r.name===ui.selected))select('')
}
export function available(name:string){return !tree.remote||!!tree.live[name]}
