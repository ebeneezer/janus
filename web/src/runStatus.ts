// SPDX-License-Identifier: GPL-3.0-or-later
import type {Header} from './tasks'

export type Run={
 changes?:{devices?:boolean,restore?:boolean,count:number,planned:number,items:{
  kind:'added'|'removed'|'modified'|'unstable'|'block'|'char'|'hardlink'|'attributes'|'xattrs'|'owner'|'time'|'mode'|'existing',major?:number,minor?:number,path:string,before?:number,after?:number
 }[]}
 state:'waiting'|'running'|'complete'|'failed'|'stopped'
 waiting_for_repo?:boolean,stopping?:boolean,due?:number,error?:string,bytes?:number,total?:number,files?:number
 compression?:number,range?:[number,number],recent?:[number,string][]
 chart?:number[],rate?:number,files_per_second?:number,average?:number,elapsed?:number
}

export function runChanges(row:Header,r?:Run){
 if(row.disabled||!r?.changes?.count||r.stopping)return
 if(r.state==='complete'||r.state==='waiting'&&r.due)return r.changes
}

export function status(row:Header,r?:Run){
 if(row.disabled)return 'Disabled'
 if(!r)return 'Defined'
 if(r.stopping)return 'Stopping…'
 if(r.state==='running'&&r.waiting_for_repo)return 'Repo Busy'
 if(row.kind==='backup'&&r.state==='running'&&r.total)return r.bytes===r.total?'Saving archive…':'Sending backup…'
 if(r.state==='running'&&!r.bytes)return r.total?'Reading archive…':'Preparing…'
 if(r.state==='waiting'&&r.due)return 'Waiting · '+new Date(r.due).toLocaleString()
 if(runChanges(row,r))return warning(row,r)
 return r.state[0].toUpperCase()+r.state.slice(1)
}

export function warning(row:Header,r?:Run){
 const changes=runChanges(row,r)
 if(!changes)return ''
 if(r?.state==='complete')return 'Completed with warnings'
 return changes.restore||changes.devices?'Last restore had warnings':'Last backup had warnings'
}
