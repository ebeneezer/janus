// SPDX-License-Identifier: GPL-3.0-or-later
import {editing} from './editing.svelte'
import {ui} from './state.svelte'
import {tree,root} from './servers.svelte'
export const panes=$state({left:null as boolean|null,mid:false,right:false})
type Field=keyof typeof panes
export function empty(field:Field){
	const focus=editing.current?.server||ui.active||tree.opened
	if(field==='right')return tree.remote&&!ui.selected&&!editing.current
	if(field==='mid')return !focus||(!ui.repos.some(r=>root(r)===focus)&&!tree.all.some(h=>h.name===focus&&h.canCreate))
	return false
}
export function folded(field:Field){
	if(field==="left"&&tree.configure)return !!panes.left
 return empty(field)||(panes[field]??!!(editing.current||ui.active))
}

// Leave room only for visible neighbours, their rails and both dividers.
export function reserve(){
 return 12+(folded('mid')?54:300)+(folded('right')?54:300)
}
