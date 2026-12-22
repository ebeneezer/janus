// SPDX-License-Identifier: GPL-3.0-or-later
import {read} from './catalog'
import type {Repo} from './api'
export type Metrics={files:number,bytes:string,written:string|null,latest_ns:string|null}
type Inventory={repositories:string[],borg_version:'1'|'2',metrics?:Record<string,Metrics>|null}
export async function inventory(name:string,signal?:AbortSignal){
 const data=await read<Inventory>({server:name,view:'repositories'},signal)
 const repos:Repo[]=data.repositories.map(r=>({
  name:r,server:name,location:'',schema_version:1,metrics:data.metrics?.[r]
 }))
 return {repos,series:data.borg_version}
}
