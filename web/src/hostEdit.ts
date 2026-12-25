// SPDX-License-Identifier: GPL-3.0-or-later
import {request} from './api'
export type Database={backend:'postgresql'|'mariadb'|'mysql'|'sqlite'|null,host:string,port:number,user:string,catalog:string,state:string}
export type Addresses=Record<string,string>
export type Policy={compression:string,level:number,auto:boolean,parallel:number,lock_seconds:number,idle_seconds:number,purge_days:number,completed_task_days:number,prune_days:number,compact_days:number,prune_interval_days:number}
export type Host={
 database?:Database
 backup?:Policy
 name:string,bind:string|null,readonly borg_version:'1'|'2'|null,loglevel:number|null,
 indexer:{enabled:boolean,interval_seconds:number},clients:Addresses,replicas:Addresses
}
export type Config={host:Host,revision:string}
export async function settings(name:string,value?:Config){
 if(value?.host.database)validateDatabase(value.host.database)
 const url='client/hosts/'+encodeURIComponent(name)
 const result=await request<Config&{error?:string}>(url,value?'PUT':'GET',value,value?38000:12000)
 if(result.error)throw Error(result.error)
 return result
}
export function network(h:Host){
 return JSON.stringify([h.name,h.bind,h.clients,h.replicas])
}

// Keep pasted connection strings and passwords out of host updates.
function validateDatabase({host,user,catalog,state}:Database){
 if([host,user,catalog,state].some(s=>/:\/\/|\bpassword\s*=/i.test(s)))
  throw Error('Enter individual database parameters. Keep connection strings and passwords on the server.')
}
