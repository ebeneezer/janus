// SPDX-License-Identifier: GPL-3.0-or-later
import {loadPage} from './loadPage'

type Cursor=[boolean,string]
type Entry={name:string,file:boolean,available:boolean}
export type Page={root:string,rows:Entry[],writable:boolean,next:Cursor|null,skipped:number}
export class Picker {
	path=$state('')
	suffix=$state('')
	resolve=false
	filter=$state('')
	page=$state<Page>()
	previous=$state<Cursor[]>([])
	selected=$state<string[]>([])
	error=$state(false)
	backup:boolean
	constructor(backup:boolean,initial:string){
		this.backup=backup
		if(backup)this.selected=[...new Set(initial.split('\n').filter(Boolean))]
		else if(initial.startsWith('/')){this.path=initial.replace(/\/+$/,'')||'/';this.resolve=true}
	}
	get rows(){
		return (this.page?.rows??[]).map(row=>{
			const path=this.path==='/'?'/'+row.name:this.path?this.path+'/'+row.name:row.name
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
			crumbs.push((crumbs.at(-1)==='/'?'':crumbs.at(-1))+'/'+name)
		return crumbs
	}
	open(path:string,filter=''){
		if(path!==this.path)this.suffix=''
		this.resolve=false
		this.previous=[]
		this.path=path
		this.filter=filter
	}
	toggle(path:string){
		this.selected=this.selected.includes(path)?this.selected.filter(n=>n!==path):[...this.selected,path]
	}
	load(){
		return loadPage(this)
	}
}
