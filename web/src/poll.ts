// SPDX-License-Identifier: GPL-3.0-or-later
import {read} from './catalog'
import {progress,type Indexer} from './indexing.svelte'
import {inventory} from './peers'
import {ui} from './state.svelte'

export type Status={ping_ms?:number,indexer?:Indexer,version:string,cpu_percent:number|null,deadline?:number}
export function poll(server:string,show:(data:Status|null)=>void){
 const stop=new AbortController()
 const {signal}=stop
 let timer=0,busy=false,stamp=''
 async function update(){
  if(busy||document.hidden||signal.aborted)return
  busy=true
  clearTimeout(timer)
  let delay=5000
  try{
   const next=await read<Status>({view:'status',server},signal)
   if(signal.aborted)return
   const idx=next.indexer
   if(idx?.enabled&&idx.remaining_ms!=null){
    next.deadline=performance.now()+idx.remaining_ms
    delay=Math.min(delay,Math.max(800,idx.remaining_ms+110))
   }
   if(Object.values(idx?.repositories??{}).some(r=>r.stage==='checking'))delay=650
   show(next)
   progress.info=idx
   const cycle=Object.values(idx?.repositories??{}).map(r=>r.checked_ms).join()
   if(cycle!==stamp){
    const info=await inventory(server,signal).catch(()=>null)
    if(!info||signal.aborted)return
    for(const row of ui.repos.filter(r=>r.server===server)){
     const repo=info.repos.find(r=>r.name===row.name)
     row.metrics=repo?.metrics
     row.backup=repo?.backup
    }
    stamp=cycle
   }
  }catch{
   if(!signal.aborted){show(null);progress.info=undefined}
  }finally{
   busy=false
   if(!signal.aborted)timer=window.setTimeout(update,delay)
  }
 }
 const kick=()=>{clearTimeout(timer);timer=window.setTimeout(update,350)}
 window.addEventListener('janus-check',kick)
 document.addEventListener('visibilitychange',update)
 void update()
 return ()=>{clearTimeout(timer);stop.abort();window.removeEventListener('janus-check',kick);document.removeEventListener('visibilitychange',update)}
}
