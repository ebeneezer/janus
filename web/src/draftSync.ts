// SPDX-License-Identifier: GPL-3.0-or-later
import {request} from './api'
import {snapshot,restore} from './draftState'
import {ui} from './state.svelte'
type Writer={saved:string,pending:Promise<void>,timer?:ReturnType<typeof setTimeout>}
const writers=new Map<string,Writer>()
const url=(name:string)=>'client/draft?server='+encodeURIComponent(name)
export async function loadDraft(name:string){
	if(writers.has(name))return
	const record=await request<ReturnType<typeof snapshot>>(url(name))
	if(writers.has(name))return
	restore(name,record)
	writers.set(name,{saved:JSON.stringify(snapshot(name)),pending:Promise.resolve()})
}
export function discard(name:string){
	const w=writers.get(name)
	if(!w)return
	clearTimeout(w.timer)
	w.saved='null'
}
export function sync(name:string){
	const w=writers.get(name)
	if(!w)return
	const body=JSON.stringify(snapshot(name))
	clearTimeout(w.timer)
	w.timer=setTimeout(()=>void flush(name,body).catch(()=>{}),320)
}
export async function flush(name:string,body=JSON.stringify(snapshot(name))){
	const w=writers.get(name)
	if(!w)return
	clearTimeout(w.timer)
	w.pending=w.pending.catch(()=>{}).then(async()=>{
		if(body===w.saved)return
		try{
			await request(url(name),'PUT',JSON.parse(body))
			w.saved=body
		}catch(e){
			ui.error='Unable to save the draft on '+name+'.'
			throw e
		}
	})
	await w.pending
}
