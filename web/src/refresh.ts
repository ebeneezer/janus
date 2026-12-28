// SPDX-License-Identifier: GPL-3.0-or-later
import {loadLayout} from './layout.svelte'
import {request,type Client} from './api'
import {ui,select} from './state.svelte'
import {tree,open,type Server} from './servers.svelte'
import {inventory} from './peers'
import {expireDraft} from './expireDraft'
import {loadDraft} from './draftSync'
export async function refresh(){
	if(ui.busy||ui.loading&&ui.client)return
	ui.loading=true
	ui.error=''
	try{
		const first=!ui.client
		const client=await request<Client>("client")
		if(client.android)ui.client=client
		const [peers]=await Promise.all([request<string[]>("client/peers"),loadLayout()])
		const hosts=await Promise.all(peers.map(async name=>{
			try{
				const info=await inventory(name)
				await loadDraft(name)
				expireDraft(name,info.repos)
				return {name,...info}
			}catch{return {name,repos:ui.repos.filter(r=>r.server===name),series:undefined,canCreate:false,canBackup:false}}
		}))
		tree.all=hosts.map(h=>({name:h.name,borg_version:h.series,canCreate:h.canCreate,canBackup:h.canBackup} as Server))
		ui.repos=hosts.flatMap(h=>h.repos)
		if(first||!tree.opened&&peers.length&&!ui.active)open(tree.all.find(h=>h.borg_version)?.name??'')
		ui.client=client
		ui.online=true
		if(ui.selected&&!ui.repos.some(r=>r.name===ui.selected&&r.server===ui.active))select('')
	}catch(e){ui.online=false;ui.error=String(e)}
	finally{ui.loading=false}
}
