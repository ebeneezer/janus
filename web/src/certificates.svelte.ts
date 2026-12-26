// SPDX-License-Identifier: GPL-3.0-or-later
import {request} from './api'
import {defaults,issue,type Mode,type Report} from './certificates'

export class Certificates {
	current=$state.raw<Report>()
	draft=$state(defaults('automatic'))
	dns=$state(false)
	token=$state('')
	busy=$state(false)
	error=$state('')

	get stored(){
		const c=this.current
		return !!c?.has_token&&c.settings.zone===this.draft.zone
	}
	get changed(){
		const saved=this.current?.settings
		return !!saved&&(!!this.token||this.dns!==!!saved.zone||
			(Object.keys(saved) as (keyof typeof saved)[]).some(k=>saved[k]!==this.draft[k]))
	}
	get issue(){
		return issue(this.draft,this.dns,this.token,this.stored)
	}
	get ready(){
		return this.changed&&!this.issue
	}
	select(mode:Mode){
		const saved=this.current?.settings
		this.draft=saved?.mode===mode?{...saved}:defaults(mode)
		this.challenge(!!this.draft.zone)
	}
	challenge(dns:boolean){
		this.dns=dns
		this.token=''
		if(!dns)this.draft.zone=''
	}
	async update(save=false){
		if(this.busy||save&&!this.ready)return
		this.busy=true
		this.error=''
		try{
			const revision=this.current?.revision
			const data=save?{revision,settings:{...this.draft,token:this.token}}:undefined
			const next=await request<Report>('client/https',save?'PUT':'GET',data)
			if(!save&&this.changed){
				if(next.revision!==revision)throw Error('Settings changed elsewhere. Reopen client settings.')
				this.current=next
			}else{
				this.current=next
				this.select(next.settings.mode)
			}
		}catch(e){
			this.error=e instanceof Error?e.message:String(e)
		}finally{this.busy=false}
	}
}
