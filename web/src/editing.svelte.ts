// SPDX-License-Identifier: GPL-3.0-or-later
import {SvelteMap} from 'svelte/reactivity'
import {editDraft} from './editDraft'
import type {Header,Task,Item} from './tasks'
import type {Draft} from './drafts.svelte'

export class Edit {
	draft!:Draft
	repo=$state('')
	selecting=$state(false)
	items=new SvelteMap<string,Item>()
	constructor(readonly row:Header,readonly copy:boolean,task:Task){
		this.draft=$state(editDraft(task))
		const a=task.action
		this.repo=a.kind==='backup'?a.repo:a.items[0].repo
		if(a.kind==='restore')for(const item of a.items){
			this.items.set(JSON.stringify([row.server,item.repo,item.generation,item.origin,item.path]),item)
		}
	}
	get backup(){return this.row.kind==='backup'}
	get activate(){return !this.copy&&!this.row.disabled}
	get saveLabel(){
		if(this.copy)return 'Save copy'
		if(!this.activate)return 'Save changes'
		return this.draft.delay?'Save and schedule':'Save and start'
	}
	get server(){return this.row.server}
	entries(repo:string){return [...this.items.values()].filter(i=>i.repo===repo)}
	focus(repo:string){
		this.repo=repo
		this.selecting=!this.backup
	}
}
export const editing=$state({current:null as Edit|null,loading:false})
export function visible(row:Header){
	const e=editing.current
	return !e||e.copy||row.server!==e.server||row.id!==e.row.id
}
