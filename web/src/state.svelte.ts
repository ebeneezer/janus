// SPDX-License-Identifier: GPL-3.0-or-later
import {panes} from './panes.svelte'
import {tree,root} from './servers.svelte'
import { repositories, request, type Repo, type Client } from './api'

export type BrowserAccess={id:string,client:string,peer:string,code:string}
export const ui = $state({
	browsers:[] as BrowserAccess[],
	client:null as Client|null, repos:[] as Repo[], active:'', selected:'',
	panel:'new' as 'new'|'edit'|'host', settings:false, query:'', online:false,
	loading:true, busy:false, error:'', message:'', revision:0
})

export function select(name:string,host=ui.active||tree.opened) {
	const r = ui.repos.find(r=>r.name === name && (!tree.remote||r.server===host))
	ui.settings = false
	if(r)panes.right=false
	ui.selected = r?.name ?? ''
	ui.active = r ? root(r) : ''
	ui.panel = r ? 'edit' : 'new'
	ui.error = ui.message = ''
	ui.revision++
}

export {refresh} from './refresh'

export async function change(repo:Repo, remove=false) {
	if (ui.busy) return
	const name = repo.name
	ui.busy = true
	ui.error = ui.message = ''
	try {
		if (!remove && ui.panel==='new' && (await repositories()).some(r=>r.name===name))
			throw new Error('This name is already in use.')
		if (!repo.secret_ref) delete repo.secret_ref
		if (!repo.server) delete repo.server
		await request('repos/'+encodeURIComponent(name),remove?'DELETE':'PUT',remove?undefined:repo)
		ui.repos = ui.repos.filter(r=>r.name!==name)
		if (!remove) ui.repos.push(repo)
		ui.query = ''
		select(remove?'':name)
		ui.message = remove?'Definition removed.':'Repository saved.'
	} catch(e) { ui.error=String(e) }
	finally { ui.busy=false }
}
