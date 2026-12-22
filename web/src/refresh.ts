// SPDX-License-Identifier: GPL-3.0-or-later
import {loadLayout} from './layout.svelte'
import {request,type Client} from './api'
import {ui,select} from './state.svelte'
import {tree,open,type Server} from './servers.svelte'
import {inventory} from './peers'
import {loadDraft} from './draftSync'
export async function refresh(){
	if(ui.busy||ui.loading&&ui.client)return
	ui.loading=true
	ui.error=''
	try{
		const [client,peers]=await Promise.all([request<Client>('client'),request<string[]>('client/peers'),loadLayout()])
		if(!peers.length)throw Error('No Janus server configured.')
		const hosts=await Promise.all(peers.map(async name=>{
			try{
				const info=await inventory(name)
				await loadDraft(name)
				return {name,...info}
			}catch{return {name,repos:[],series:undefined,canCreate:false}}
		}))
		tree.all=hosts.map(h=>({name:h.name,borg_version:h.series,canCreate:h.canCreate} as Server))
		ui.repos=hosts.flatMap(h=>h.repos)
		if(!ui.client)open(tree.all[0]?.name??'')
		ui.client=client
		ui.online=true
		if(ui.selected&&!ui.repos.some(r=>r.name===ui.selected&&r.server===ui.active))select('')
		const down=hosts.filter(h=>!h.series)
		if(down.length)ui.error='Unavailable: '+down.map(h=>h.name).join(', ')
	}catch(e){ui.online=false;ui.error=String(e)}
	finally{ui.loading=false}
}
