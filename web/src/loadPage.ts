// SPDX-License-Identifier: GPL-3.0-or-later
import {request} from './api'
import type {Page,Picker} from './picker.svelte'

export function loadPage(p:Picker){
	const {path,filter,backup,resolve}=p
	const after=p.previous.at(-1)
	p.error=false
	p.page=undefined
	let active=true
	const timer=setTimeout(async()=>{
		try{
			if(resolve){
				const {base}=await request<{base:string}>('client/paths','POST',{path,backup,plan:true})
				if(!active)return
				p.resolve=false
				if(base!==path){
					p.open(base)
					p.suffix=path.slice(base.length).replace(/^\//,'')
					return
				}
			}
			const page=await request<Page>('client/paths','POST',{path,filter,backup,after})
			if(!active)return
			if(!path&&page.rows.length===1&&page.rows[0].name==='/'&&page.rows[0].available)
				p.open('/')
			else p.page=page
		}catch{if(active)p.error=true}
	},filter?160:0)
	return ()=>{active=false;clearTimeout(timer)}
}
