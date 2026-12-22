// SPDX-License-Identifier: GPL-3.0-or-later
import {tree,loadServers,open,root} from './servers.svelte'
import { repositories, request, type Repo, type Client } from './api'

export const ui = $state({
	client:null as Client|null, repos:[] as Repo[], active:'', selected:'',
	panel:'new' as 'new'|'edit'|'host', settings:false, query:'', online:false,
	loading:true, busy:false, error:'', message:'', revision:0
})

export function select(name:string) {
	const r = ui.repos.find(r=>r.name === name)
	ui.settings = false
	ui.selected = r?.name ?? ''
	ui.active = r ? root(r) : ''
	ui.panel = r ? 'edit' : 'new'
	ui.error = ui.message = ''
	ui.revision++
}

export async function refresh() {
	if (ui.busy) return
	ui.loading = true
	ui.error = ''
	try {
		const [client, repos] = await Promise.all([request<Client>('client'), repositories(),loadServers()])
		if(!ui.client)open(tree.all[0]?.name ?? '')
		ui.client = client
		ui.repos = repos
		ui.online = true
		if (ui.selected && !repos.some(r=>r.name===ui.selected)) select('')
	} catch(e) {
		ui.online = false
		ui.error = String(e)
	} finally { ui.loading = false }
}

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
