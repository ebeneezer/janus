// SPDX-License-Identifier: GPL-3.0-or-later
import type {Edit} from './editing.svelte'
import {editing} from './editing.svelte'
import {guarded} from './taskCommands'
import {request} from './api'
import {refreshTasks,store} from './taskbar.svelte'
import {plan,type Task,type Action} from './tasks'
import {pathsFor,checkPins} from './checkTasks'

export async function saveEdit(e:Edit){
	const paths=pathsFor(e.draft,e.backup)
	const action:Action=e.backup?{kind:'backup',paths,repo:e.repo}
		:{kind:'restore',target:paths[0],items:[...e.items.values()]}
	const task:Task={...plan(e.server,e.draft),action,schema_version:1,disabled:!!e.row.disabled}
	if(action.kind==='restore')await checkPins(e.server,action.items)
	if(e.copy)await store(task)
	else{
		await request(guarded(e.row)+(e.activate?'&activate=true':''),'PUT',task)
		await refreshTasks()
	}
	editing.current=null
}
