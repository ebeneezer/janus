// SPDX-License-Identifier: GPL-3.0-or-later
import {request} from './api'
import type {Header,Task} from './tasks'
import {ui} from './state.svelte'
import {tree} from './servers.svelte'
import {editing} from './editing.svelte'
export const focus=()=>editing.current?.server||ui.active||tree.opened
export const url='client/definitions'
export const bar=$state({items:[] as Header[],error:''})
let seq=0
async function headers(server:string){
	const rows:Header[]=[]
	const path=url+'?server='+encodeURIComponent(server)
	for(;;){
		const after=rows.length?'&after='+rows.at(-1)!.id:''
		const page=await request<Header[]>(path+after)
		rows.push(...page)
		if(page.length<50)return rows
	}
}
export async function refreshTasks(){
	const current=++seq, server=focus()
	if(!server){bar.items=[];bar.error='';return}
	try{
		const rows=await headers(server)
		if(current!==seq||focus()!==server)return
		bar.items=rows.filter(r=>r.server===server).sort((a,b)=>b.id.localeCompare(a.id))
		bar.error=''
	}catch{if(seq===current&&focus()===server)bar.error='Could not load definitions.'}
}
export async function store(task:Task,activate=false){
	const random=Array.from(crypto.getRandomValues(new Uint8Array(10)),x=>x.toString(16).padStart(2,'0')).join('')
	const id=Date.now().toString(16).padStart(12,'0')+random
	await request(url+'/'+id+(activate?'?activate=true':''),'PUT',task)
	await refreshTasks()
}
