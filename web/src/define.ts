// SPDX-License-Identifier: GPL-3.0-or-later
import {flush} from "./draftSync"
import {pathsFor,checkPins} from './checkTasks'
import {marks} from './catalog'
import {plan,itemFor,type Action} from './tasks'
import {forget,type Draft} from './drafts.svelte'
import {store} from './taskbar.svelte'
import {ui} from './state.svelte'
import {open} from './servers.svelte'

export async function define(server:string,repo:string,backup:boolean,draft:Draft,keys:string[]){
	if(ui.busy)return
	const time=plan(server,draft)
	const paths=pathsFor(draft,backup)
	const action:Action=backup?{kind:'backup',repo,paths}:{kind:'restore',target:paths[0],items:keys.map(itemFor)}
	ui.busy=true
	try{
		if(action.kind==='restore')await checkPins(server,action.items)
		await store({...time,action,schema_version:1},backup)
		if(!backup)keys.forEach(k=>marks.delete(k))
		forget(server,backup?repo:undefined)
		const cleared=await flush(server).then(()=>true,()=>false)
		open(server)
		if(!cleared)ui.error='Definition saved. Could not clear the draft.'
	}finally{ui.busy=false}
}
