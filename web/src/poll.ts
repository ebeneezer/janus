// SPDX-License-Identifier: GPL-3.0-or-later
import {read} from './catalog'
import {progress,type Indexer} from './indexing.svelte'
import {inventory} from './peers'
import {ui} from './state.svelte'

export type Status={indexer?:Indexer,version:string,cpu_percent:number|null,deadline?:number}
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
   show(next)
   progress.info=idx
   const cycle=Object.values(idx?.repositories??{}).map(r=>r.checked_ms).join()
   if(cycle!==stamp){
    const info=await inventory(server,signal).catch(()=>null)
    if(!info||signal.aborted)return
    for(const row of ui.repos.filter(r=>r.server===server)){
     row.metrics=info.repos.find(r=>r.name===row.name)?.metrics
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
 document.addEventListener('visibilitychange',update)
 void update()
 return ()=>{clearTimeout(timer);stop.abort();document.removeEventListener('visibilitychange',update)}
}
