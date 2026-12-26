// SPDX-License-Identifier: GPL-3.0-or-later
import {send} from "./transport"
import {SvelteMap,SvelteSet} from 'svelte/reactivity'
export type Context={server:string,repo:string,generation:string,criteria?:object|null}
export type Entry={latest_ns?:string|null,latest?:Pick<Version,'archive'|'started'|'ordinal'>,files:number,folders:number,bytes:string,file:number|null,origin:number,path:string,label:string,leaf:boolean,folder:boolean,count:number}
export type Version={archive:string,ordinal:number,started:string,name:string,size:string|null,user:string|null,
	group:string|null,uid:string|null,gid:string|null,mode:string,mtime:string,matched:boolean}
export type Page<T>={items:T[],more:boolean,generation:string}
export type Mark={entry:Entry,version?:Version}
export const branches=new SvelteSet<string>()
export const marks=new SvelteMap<string,Mark>()
export const markKey=(c:Context,e:Entry)=>JSON.stringify([c.server,c.repo,c.generation,e.origin,e.path])
export const when=(v:Pick<Version,'started'>)=>new Date(v.started).toLocaleString(undefined,{dateStyle:'medium',timeStyle:'medium'})
export async function read<T>(body:object,signal?:AbortSignal):Promise<T>{
	const timeout=AbortSignal.timeout(65000)
	const res=await send('/api/catalog/read',{method:'POST',headers:{'Content-Type':'application/json'},
		body:JSON.stringify(body),signal:signal?AbortSignal.any([timeout,signal]):timeout,cache:'no-store'})
	if(!res.ok)throw new Error('Unable to read the catalog. Please retry.')
	return res.json()
}
