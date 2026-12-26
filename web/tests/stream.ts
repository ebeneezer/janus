// SPDX-License-Identifier: GPL-3.0-or-later
import {mount,tick,unmount} from 'svelte'
import ServerStatus from '../src/ServerStatus.svelte'
import {observe} from '../src/discovery'
import {draftFor} from '../src/drafts.svelte'
import {flush} from '../src/draftSync'
import {exclusions} from "./exclusions"

class Feed{
 static streams=new Map<string,Feed>()
 closed=false
 onmessage?:(e:{data:string})=>void
 constructor(path:string){Feed.streams.set(path,this)}
 close(){this.closed=true}
}
export async function reconnect(){
 window.EventSource=Feed as unknown as typeof EventSource
 const stop=observe()
 const view=mount(ServerStatus,{target:document.body,props:{count:1}})
 const peers=Feed.streams.get('/api/client/peers/events')!
 const metrics=()=>Feed.streams.get('/api/client/metrics/Hive')
 const connected=async()=>{
  peers.onmessage!({data:JSON.stringify({names:['Hive'],series:{Hive:'2'}})})
  await tick()
 }
 await connected()
 const before=metrics()
 if(!before||before.closed)throw Error('Missing first status')
 draftFor('Hive','Photos').path='/unsaved'
 let finish!:()=>void, writes=0
 const saved=new Promise<void>(resolve=>finish=resolve)
 const fetch=window.fetch
 window.fetch=async(path,init)=>{
  if(init?.method!=='PUT')return fetch(path,init)
  if(!String(init.body).includes('/unsaved'))throw Error('Wrong draft')
  writes++
  finish()
  return new Response(null,{status:204})
 }
 await connected()
 if(!before.closed||!metrics()||metrics()?.closed)throw Error('Stale metrics')
 await Promise.race([saved,new Promise((_,reject)=>setTimeout(()=>reject(Error('Draft not saved')),2500))])
 await flush('Hive')
 if(writes!==1)throw Error('Duplicate draft')
 window.fetch=fetch
 await exclusions(data=>peers.onmessage!({data}))
 stop()
 await unmount(view)
 if(!peers.closed||!metrics()?.closed)throw Error('Leaked subscriber')
}
