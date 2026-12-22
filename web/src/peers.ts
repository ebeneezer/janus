// SPDX-License-Identifier: GPL-3.0-or-later
import {read} from './catalog'
import type {Repo} from './api'
export async function inventory(name:string){
	const data=await read<{repositories:string[],borg_version:'1'|'2'}>({server:name,view:'repositories'})
	const repos:Repo[]=data.repositories.map(r=>({name:r,server:name,location:'',schema_version:1}))
	return {repos,series:data.borg_version}
}
