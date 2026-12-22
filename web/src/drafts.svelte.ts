// SPDX-License-Identifier: GPL-3.0-or-later
import {initial} from './calendar'
import {marks} from './catalog'
export function keysFor(server:string,repo?:string){
	const scope=repo===undefined?[server]:[server,repo]
	const prefix=JSON.stringify(scope).slice(0,-1)+','
	return [...marks.keys()].filter(key=>key.startsWith(prefix))
}
export function countRepos(keys:string[]){
	return new Set(keys.map(key=>JSON.parse(key)[1])).size
}
export type Draft=ReturnType<typeof initial>&{
	name?:string, path:string, delay:boolean, start:string, repeat:boolean, every:number, unit:number
}
export const drafts=$state<Record<string,Draft>>({})
export function draftFor(server:string,backupRepo?:string){
	const id=JSON.stringify([server,backupRepo])
	if(!drafts[id])drafts[id]={...initial(),path:'',delay:false,start:'',repeat:false,every:1,unit:1440}
	return drafts[id]
}
export function forget(server:string,backupRepo?:string){
	delete drafts[JSON.stringify([server,backupRepo])]
}
