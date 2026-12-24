// SPDX-License-Identifier: GPL-3.0-or-later
import {request} from './api'
export type Addresses=Record<string,string>
export type Policy={compression:string,level:number,auto:boolean,parallel:number,lock_seconds:number,idle_seconds:number,quota_gb:number,purge_days:number,completed_task_days:number,prune_days:number,compact_days:number,prune_interval_days:number}
export type Host={
 backup?:Policy
 name:string,bind:string|null,readonly borg_version:'1'|'2'|null,loglevel:number|null,
 indexer:{enabled:boolean,interval_seconds:number},clients:Addresses,replicas:Addresses
}
export type Config={host:Host,revision:string}
export async function settings(name:string,value?:Config){
 const url='client/hosts/'+encodeURIComponent(name)
 const result=await request<Config&{error?:string}>(url,value?'PUT':'GET',value)
 if(result.error)throw Error(result.error)
 return result
}
export function network(h:Host){
 return JSON.stringify([h.name,h.bind,h.clients,h.replicas])
}
