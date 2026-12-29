// SPDX-License-Identifier: GPL-3.0-or-later
import {SvelteSet} from 'svelte/reactivity'
import {request} from './api'
import type {Header} from './tasks'
import {bar,refreshTasks} from './taskbar.svelte'
import type {Run} from './runStatus'

export type {Run}
export const scrolling=new SvelteSet<string>()
export const activity=$state({rows:{} as Record<string,Run>,offline:false})
export function progress(row:Header){
 const active=activity.rows[row.server+':'+row.id]
 if(!active)return row.run
 const live=row.kind==='backup'&&!row.disabled
  &&!activity.offline&&!bar.error&&!active.waiting_for_repo&&!active.stopping
 return {...active,state:'running' as const,compression:live?active.compression:undefined}
}
export async function command(row:Header,stop:boolean){
 await request(stop?'client/stop':'client/runs','POST',row)
 await refreshTasks()
}
export function observe(){
 let done=false,timer=0,tick=0
 async function poll(){
  if(done)return
  const watch=scrolling.size||bar.items.some(r=>['running','waiting'].includes(progress(r)?.state||''))
  try{
   if(watch){
    const rows=await request<Record<string,Run>>('client/runs')
    if(done)return
    if(Object.keys(activity.rows).some(key=>!rows[key])){
     await refreshTasks()
     if(done)return
     tick=0
    }
    for(const key of scrolling)if(!rows[key])scrolling.delete(key)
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
