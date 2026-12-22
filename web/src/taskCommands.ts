// SPDX-License-Identifier: GPL-3.0-or-later
import {request} from './api'
import {Edit,editing} from './editing.svelte'
import {panes} from './panes.svelte'
import {refreshTasks,url} from './taskbar.svelte'
import {ui} from './state.svelte'
import type {Task,Header} from './tasks'

export const address=(row:Header)=>url+'/'+row.id+'?server='+encodeURIComponent(row.server)
export const guarded=(row:Header)=>address(row)+'&revision='+(row.revision??0)

export async function beginEdit(row:Header,copy:boolean){
	if(editing.current||editing.loading||ui.busy)return
	editing.loading=true
	try{
		const task=await request<Task>(address(row))
		if(task.server!==row.server||task.action.kind!==row.kind)throw Error('Reload the task list.')
		editing.current=new Edit(row,copy,task)
		panes.right=false
		panes.mid=false
		ui.settings=false
	}finally{editing.loading=false}
}

export async function changeTask(row:Header,remove:boolean){
	await request(guarded(row),remove?'DELETE':'PATCH',remove?undefined:{disabled:!row.disabled})
	await refreshTasks()
}
