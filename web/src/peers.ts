// SPDX-License-Identifier: GPL-3.0-or-later
import {read} from './catalog'
import type {Repo} from './api'
export type Metrics={files:number,bytes:string,written:string|null,latest_ns:string|null}
type Inventory={backup?:string[],repositories:string[],borg_version:'1'|'2',metrics?:Record<string,Metrics>|null}
export async function inventory(name:string,signal?:AbortSignal){
 const data=await read<Inventory>({server:name,view:'repositories'},signal)
 const repos:Repo[]=data.repositories.map(r=>({
  name:r,server:name,backup:data.backup?.includes(r)??false,location:'',schema_version:1,metrics:data.metrics?.[r]
 }))
 return {repos,series:data.borg_version}
}

import {ui} from './state.svelte'
export function writable(server:string,name?:string){
 return ui.repos.some(r=>r.server===server&&r.name===name&&r.backup)
}
