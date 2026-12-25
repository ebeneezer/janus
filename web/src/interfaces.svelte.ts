// SPDX-License-Identifier: GPL-3.0-or-later
import {request} from './api'
import {tick} from 'svelte'

type Selection=string[]|null
type Binding={
	interfaces:{name:string,addresses:string[]}[]
	selected:Selection
	port:number
	fixed:boolean
	revision:string
	tailscale:boolean
}
const path='client/interfaces'

export class Interfaces {
	current=$state.raw<Binding>()
	draft=$state<Selection>([])
	open=$state(false)
	busy=$state(false)
	error=$state('')
	button?:HTMLButtonElement

	get valid(){
		const c=this.current,d=this.draft
		if(!c?.revision||c.fixed||this.error||this.busy)return false
		if(!c.interfaces.length)return false
		if(!d)return c.selected!==null
		return d.length>0&&d.every(n=>c.interfaces.some(i=>i.name===n))
			&&(d.length!==c.selected?.length||d.some(n=>!c.selected?.includes(n)))
	}
	toggle(name:string){
		const d=this.draft??[]
		this.draft=d.includes(name)?d.filter(n=>n!==name):[...d,name]
	}
	expand(){
		if(this.current)this.draft=this.current.selected
		this.open=true
	}
	close(){
		if(this.busy)return
		this.open=false
		void tick().then(()=>this.button?.focus())
	}
	async update(save=false){
		if(this.busy||save&&!this.valid)return
		this.busy=true
		this.error=''
		try{
			this.current=await request<Binding>(path,save?'PUT':'GET',
				save?{selected:this.draft,revision:this.current?.revision}:undefined)
		}catch(e){
			this.error=e instanceof Error?e.message:String(e)
		}finally{this.busy=false}
		if(!this.error&&this.open)this.close()
	}
}
