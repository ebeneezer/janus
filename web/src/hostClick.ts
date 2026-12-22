// SPDX-License-Identifier: GPL-3.0-or-later
import {editing} from './editing.svelte'
import {ui} from './state.svelte'
import {open,tree} from './servers.svelte'
import {snapshot} from './draftState'
export function hostClick(name:string,expanded:boolean){
	if(editing.current){
		tree.pending=editing.current.server===name?'':name
		return
	}
	const current=ui.active||tree.opened
	if(current&&current!==name&&snapshot(current)){
		tree.pending=name
		return
	}
	tree.pending=''
	if(expanded)tree.opened=''
	else open(name)
}
