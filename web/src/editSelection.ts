// SPDX-License-Identifier: GPL-3.0-or-later
import {getContext} from 'svelte'
import {marks,type Mark} from './catalog'
import type {Edit} from './editing.svelte'
import {capture} from './tasks'

// Saved archive pins stay separate from the unsaved selection on the same server.
export function selection(){
	const edit=getContext<Edit|undefined>('task-editor')
	if(!edit)return marks
	return {
		get(key:string){
			const item=edit.items.get(key)
			return item?{version:item.version??undefined}:undefined
		},
		set(key:string,m:Mark){edit.items.set(key,capture(key,m))},
		delete(key:string){edit.items.delete(key)}
	}
}
