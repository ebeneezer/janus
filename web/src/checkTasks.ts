// SPDX-License-Identifier: GPL-3.0-or-later
import type {Draft} from './drafts.svelte'
import type {Item} from './tasks'
import {read} from './catalog'

export function pathsFor(draft:Draft,backup:boolean){
	const paths=backup?draft.path.split('\n').filter(Boolean):[draft.path]
	if(!paths.length||paths.some(p=>!p.startsWith('/')||p.split('/').some(s=>s==='.'||s==='..')))
		throw Error('Use absolute paths without . or .. segments.')
	if(new Set(paths).size!==paths.length)throw Error('Remove duplicate paths.')
	return paths
}

export async function checkPins(server:string,items:Item[]){
	if(!items.length)throw Error('Select at least one file or folder.')
	const snapshots=new Map<string,string>()
	for(const item of items){
		if(snapshots.has(item.repo)&&snapshots.get(item.repo)!==item.generation)
			throw Error('Choose one catalog snapshot per repository.')
		snapshots.set(item.repo,item.generation)
	}
	for(const [repo,generation] of snapshots){
		try{await read({server,repo,generation,view:'directory'})}
		catch{throw Error('Unable to verify '+repo+'. Recheck your selection.')}
	}
}
