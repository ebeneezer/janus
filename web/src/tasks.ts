// SPDX-License-Identifier: GPL-3.0-or-later
import {calendar,type Calendar} from './calendar'
import {marks,type Mark,type Entry,type Version} from './catalog'
import type {Draft} from './drafts.svelte'
export type Pin=Pick<Version,'archive'|'started'|'ordinal'>
export type Item=Pick<Entry,'origin'|'path'|'file'|'folder'>&{bytes?:number,repo:string,generation:string,version:Pin|null}
export type Plan={name?:string,server:string,start_ms:number|null,interval_minutes:number|null,calendar?:Calendar}
export type Header=Plan&{repos?:string[],planned?:number|null,id:string,kind:'restore'|'backup',count:number,disabled?:boolean,revision?:number,destination?:string,run?:import('./runs.svelte').Run}
export type Action={kind:'restore',items:Item[],target:string}|{kind:'backup',paths:string[],repo:string}
export type Task=Plan&{schema_version:1,action:Action,disabled?:boolean}
export function itemFor(key:string):Item{
	return capture(key,marks.get(key)!)
}
export function capture(key:string,{entry:e,version}:Mark):Item{
	const [,repo,generation]=JSON.parse(key)
	const pin=version??(e.folder?null:e.latest)
	const bytes=version?Number(version.size??0):Number(e.bytes)
	return {repo,generation,bytes,file:e.file,origin:e.origin,path:e.path,folder:!version&&e.folder,
		version:pin?{archive:pin.archive,started:pin.started,ordinal:pin.ordinal}:null}
}
export function plan(server:string,d:Draft):Plan{
	const start_ms=d.delay?new Date(d.start).getTime():null
	if(start_ms!==null&&!(start_ms>Date.now()))throw Error('Choose a future start time.')
	const rule=calendar(d)
	return {name:d.name?.trim()||undefined,server,start_ms,calendar:rule,interval_minutes:d.repeat&&!rule?d.every*d.unit:null}
}
export {timing} from './timing'
