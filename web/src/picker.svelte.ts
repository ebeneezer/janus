// SPDX-License-Identifier: GPL-3.0-or-later
import {request} from './api'

type Cursor=[boolean,string]
type Entry={name:string,file:boolean,available:boolean}
type Page={root:string,rows:Entry[],writable:boolean,next:Cursor|null,skipped:number}
export class Picker {
	path=$state('')
	filter=$state('')
	page=$state<Page>()
	previous=$state<Cursor[]>([])
	selected=$state<string[]>([])
	error=$state(false)
	backup:boolean
	constructor(backup:boolean,initial:string){
		this.backup=backup
		if(backup)this.selected=[...new Set(initial.split('\n').filter(Boolean))]
		else if(initial.startsWith('/'))this.path=initial.replace(/\/+$/,'')
	}
	get rows(){
		return (this.page?.rows??[]).map(row=>{
			const path=this.path?this.path+'/'+row.name:row.name
			return {row,path,checked:this.selected.includes(path)}
		})
	}
	next(){
		if(this.page?.next)this.previous.push(this.page.next)
	}
	get crumbs(){
		const root=this.page?.root
		if(!root)return []
		const crumbs=[root]
		for(const name of this.path.slice(root.length).split('/').filter(Boolean))
			crumbs.push(crumbs.at(-1)+'/'+name)
		return crumbs
	}
	open(path:string,filter=''){
		this.previous=[]
		this.path=path
		this.filter=filter
	}
	toggle(path:string){
		this.selected=this.selected.includes(path)?this.selected.filter(n=>n!==path):[...this.selected,path]
	}
	load(){
		const {path,filter,backup}=this
		const after=this.previous.at(-1)
		this.error=false
		this.page=undefined
		let active=true
		const timer=setTimeout(async()=>{
			try{
				const page=await request<Page>('client/paths','POST',{path,filter,backup,after})
				if(active)this.page=page
			}catch{if(active)this.error=true}
		},filter?160:0)
		return ()=>{active=false;clearTimeout(timer)}
	}
}
