// SPDX-License-Identifier: GPL-3.0-or-later
import {flush} from "./draftSync"
import {marks,read} from './catalog'
import {plan,itemFor,type Action} from './tasks'
import {forget,type Draft} from './drafts.svelte'
import {store} from './taskbar.svelte'
import {ui} from './state.svelte'
import {open} from './servers.svelte'

export async function define(server:string,repo:string,backup:boolean,draft:Draft,keys:string[]){
	if(ui.busy)return
	const time=plan(server,draft)
	const paths=backup?draft.path.split('\n').filter(p=>p.length):[draft.path]
	if(!paths.length||paths.some(p=>!p.startsWith('/')||p.split('/').some(s=>s==='.'||s==='..')))
		throw Error('Use absolute paths without . or .. segments.')
	if(new Set(paths).size!==paths.length)throw Error('Remove duplicate paths.')
	const action:Action=backup?{kind:'backup',repo,paths}:{kind:'restore',target:paths[0],items:keys.map(itemFor)}
	ui.busy=true
	try{
		if(action.kind==='restore'){
			const snapshots=new Map(action.items.map(i=>[i.repo,i.generation]))
			for(const [name,generation] of snapshots){
				try{await read({server,repo:name,generation,view:'directory'})}
				catch{throw Error('Unable to verify '+name+'. Recheck your selection.')}
			}
		}
		await store({...time,action,schema_version:1})
		if(!backup)keys.forEach(k=>marks.delete(k))
		forget(server,backup?repo:undefined)
		const cleared=await flush(server).then(()=>true,()=>false)
		open(server)
		if(!cleared)ui.error='Definition saved. Could not clear the draft.'
	}finally{ui.busy=false}
}
