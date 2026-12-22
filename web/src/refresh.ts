// SPDX-License-Identifier: GPL-3.0-or-later
import {repositories,request,type Client} from './api'
import {ui,select} from './state.svelte'
import {tree,loadServers,open,type Server} from './servers.svelte'
import {inventory} from './peers'
export async function refresh(){
	if(ui.busy)return
	ui.loading=true
	ui.error=''
	try{
		const [client,peers]=await Promise.all([request<Client>('client'),request<string[]>('client/peers')])
		tree.remote=peers.length>0
		if(tree.remote){
			const hosts=await Promise.all(peers.map(async name=>{
				try{return {name,...await inventory(name)}}
				catch{ui.error+=' '+name+' unavailable.';return {name,repos:[],series:undefined}}
			}))
			tree.all=hosts.map(h=>({name:h.name,borg_version:h.series} as Server))
			ui.repos=hosts.flatMap(h=>h.repos)
		}else{
			await loadServers()
			ui.repos=await repositories()
		}
		if(!ui.client)open(tree.all[0]?.name??'')
		ui.client=client
		ui.online=true
		if(ui.selected&&!ui.repos.some(r=>r.name===ui.selected&&(!tree.remote||r.server===ui.active)))select('')
	}catch(e){ui.online=false;ui.error=String(e)}
	finally{ui.loading=false}
}
