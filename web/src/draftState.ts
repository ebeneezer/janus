// SPDX-License-Identifier: GPL-3.0-or-later
import {initial} from './calendar'
import {marks,type Mark} from './catalog'
import {drafts,keysFor,type Draft} from './drafts.svelte'
type Snapshot={schema_version:1,server:string,marks:[string,Mark][],forms:[string,Draft][]}
const belongs=(id:string,server:string)=>JSON.parse(id)[0]===server
export function snapshot(server:string):Snapshot|null{
	const selected=keysFor(server).map(k=>[k,marks.get(k)!] as [string,Mark])
	const forms=Object.entries(drafts).filter(([id,d])=>belongs(id,server)&&
		(d.name||d.path||d.delay||d.start||d.repeat||d.every!==1||d.unit!==1440))
	return selected.length||forms.length?{schema_version:1,server,marks:selected,forms}:null
}
export function restore(server:string,state:Snapshot|null){
	if(!state)return
	if(state.schema_version!==1||state.server!==server||
		state.marks.some(([key,v])=>!belongs(key,server)||!v.entry||!/^\d+$/.test(v.entry.bytes))||
		state.forms.some(([key,d])=>!belongs(key,server)||typeof d.path!=='string'))
		throw Error('Invalid server draft')
	for(const [key,value] of state.marks)marks.set(key,value)
	for(const [key,form] of state.forms)drafts[key]={...initial(),...form}
}
