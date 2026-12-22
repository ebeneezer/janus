// SPDX-License-Identifier: GPL-3.0-or-later
import {request} from './api'
import type {Header,Task} from './tasks'
export const url='client/definitions'
export const bar=$state({items:[] as Header[],error:''})
let seq=0
export async function refreshTasks(){
	const current=++seq
	try{
		const rows:Header[]=[]
		for(;;){
			const after=rows.length?'?after='+rows.at(-1)!.id:''
			const page=await request<Header[]>(url+after)
			if(current!==seq)return
			rows.push(...page)
			if(page.length<50)break
		}
		bar.items=rows.reverse()
		bar.error=''
	}catch{if(seq===current)bar.error='Could not load definitions.'}
}
export async function store(task:Task){
	const random=Array.from(crypto.getRandomValues(new Uint8Array(10)),x=>x.toString(16).padStart(2,'0')).join('')
	const id=Date.now().toString(16).padStart(12,'0')+random
	await request(url+'/'+id,'PUT',task)
	await refreshTasks()
}
