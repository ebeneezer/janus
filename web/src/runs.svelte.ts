// SPDX-License-Identifier: GPL-3.0-or-later
import {request} from './api'
import type {Header} from './tasks'
import {bar,refreshTasks} from './taskbar.svelte'

export type Run={
 state:'waiting'|'running'|'complete'|'failed'|'stopped'
 waiting_for_repo?:boolean,stopping?:boolean,due?:number,error?:string,bytes?:number,total?:number,files?:number
 chart?:number[],rate?:number,files_per_second?:number,average?:number,elapsed?:number
}
export const activity=$state({rows:{} as Record<string,Run>,offline:false})
export function progress(row:Header){
 const active=activity.rows[row.server+':'+row.id]
 return active?{...active,state:'running' as const}:row.run
}
export async function command(row:Header,stop:boolean){
 await request(stop?'client/stop':'client/runs','POST',row)
 await refreshTasks()
}
export function observe(){
 let done=false,timer=0,tick=0
 async function poll(){
  if(done)return
  const watch=bar.items.some(r=>['running','waiting'].includes(progress(r)?.state||''))
  try{
   if(watch){
    const rows=await request<Record<string,Run>>('client/runs')
    if(done)return
    if(Object.keys(activity.rows).some(key=>!rows[key])){
     await refreshTasks()
     if(done)return
     tick=0
    }
    activity.rows=rows
   }
   activity.offline=false
   if(++tick%(watch?3:5)===0)await refreshTasks()
  }catch{activity.offline=true}
  if(!done)timer=window.setTimeout(poll,watch?500:2000)
 }
 void poll()
 return ()=>{done=true;clearTimeout(timer)}
}
export function status(r?:Run,backup=false){
 if(!r)return 'Defined'
 if(r.stopping)return 'Stopping…'
 if(r.state==='running'&&r.waiting_for_repo)return 'Repo Busy'
 if(backup&&r.state==='running'&&r.total)return r.bytes===r.total?'Saving archive…':'Sending backup…'
 if(r.state==='running'&&!r.bytes)return r.total?'Reading archive…':'Preparing…'
 if(r.state==='waiting'&&r.due)return 'Waiting · '+new Date(r.due).toLocaleString()
 return r.state[0].toUpperCase()+r.state.slice(1)
}
