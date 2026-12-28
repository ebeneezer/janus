// SPDX-License-Identifier: GPL-3.0-or-later
import {SvelteSet} from 'svelte/reactivity'
import {request} from './api'
import type {Header} from './tasks'
import {bar,refreshTasks} from './taskbar.svelte'

export type Run={
 changes?:{devices?:boolean,restore?:boolean,count:number,planned:number,items:{
  kind:'added'|'removed'|'modified'|'unstable'|'block'|'char'|'hardlink'|'attributes'|'xattrs'|'owner'|'time'|'mode'|'existing',major?:number,minor?:number,path:string,before?:number,after?:number
 }[]}
 state:'waiting'|'running'|'complete'|'failed'|'stopped'
 waiting_for_repo?:boolean,stopping?:boolean,due?:number,error?:string,bytes?:number,total?:number,files?:number
 range?:[number,number],recent?:[number,string][]
 chart?:number[],rate?:number,files_per_second?:number,average?:number,elapsed?:number
}
export const scrolling=new SvelteSet<string>()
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
