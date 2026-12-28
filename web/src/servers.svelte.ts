// SPDX-License-Identifier: GPL-3.0-or-later
import {request,host,type Repo} from './api'
import {ui,select} from './state.svelte'

export type Server = {canCreate?:boolean,canBackup?:boolean,schema_version:1,name:string,host:string,port:number,borg_version?:'1'|'2'|null}
type Exclusion={confirmed:number,total:number,pending:string[]}
export const tree=$state({remote:true,exclusions:{} as Record<string,Exclusion>,live:{} as Record<string,'1'|'2'|null>,saved:0,configure:'',pending:'',all:[] as Server[], opened:'', editing:''})
export function root(r:Repo) {return r.server || host(r.location)}
export async function loadServers() {
	const list:Server[]=[]
	let cursor=''
	for (;;) {
		const rows=await request<Server[]>('servers?limit=250'+cursor)
		list.push(...rows)
		if(rows.length<250) break
		cursor='&after='+encodeURIComponent(rows[rows.length-1].name)
	}
	tree.all=list
}
export function open(name:string) {
	select('')
	tree.opened=tree.editing=name
	if(tree.all.some(h=>h.name===name)||!name) ui.panel='host'
}
export async function save(s:Server) {
	if(ui.busy) return
	ui.busy=true
	ui.message=ui.error=''
	try {
		if(!tree.editing && tree.all.some(h=>h.name===s.name))throw new Error('This host already exists.')
		await request('servers/'+encodeURIComponent(s.name),'PUT',s)
		await loadServers()
		open(s.name)
		ui.message='Host saved.'
	} catch(e) { ui.error=String(e) }
	finally { ui.busy=false }
}
