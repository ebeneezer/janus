// SPDX-License-Identifier: GPL-3.0-or-later
import {events} from "./events"
import {progress,type Indexer} from './indexing.svelte'
import {inventory,updateRepos} from './peers'
export type Status={borg_version?:string|null,ping_ms?:number,indexer?:Indexer,version:string,cpu_percent:number|null,deadline?:number}

export function subscribe(server:string,show:(data:Status|null)=>void){
 const feed=events('/api/client/metrics/'+encodeURIComponent(server))
 let stamp='',request:AbortController|undefined
 feed.onmessage=(e:MessageEvent<string>)=>{
  const next:Status=JSON.parse(e.data)
  const idx=next.indexer
  if(idx?.enabled&&idx.remaining_ms!=null)next.deadline=performance.now()+idx.remaining_ms
  show(next)
  progress.info=idx
  const cycle=String(next.borg_version)+'|'+Object.entries(idx?.repositories??{}).map(([name,r])=>name+"@"+r.published_ms).join()
  if(cycle===stamp)return
  const first=!stamp
  stamp=cycle
  if(first)return
  request?.abort()
  request=new AbortController()
  const {signal}=request
  void inventory(server,signal).then(info=>{
   if(!signal.aborted)updateRepos(server,info)
  }).catch(()=>{if(!signal.aborted)stamp="retry"})
 }
 feed.onerror=()=>{show(null);progress.info=undefined}
 return ()=>{request?.abort();feed.close()}
}
