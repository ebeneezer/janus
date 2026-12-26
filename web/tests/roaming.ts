// SPDX-License-Identifier: GPL-3.0-or-later
import {access} from './access'
import {ui,select,refresh} from '../src/state.svelte'
import {tree} from '../src/servers.svelte'
import {layout} from '../src/layout.svelte'
import {reconnect} from './stream'
import {snapshot} from '../src/draftState'

let offline=false, removed=false
const server='Hive', repo='Photos'
const draft={schema_version:1,server,marks:[],forms:[[JSON.stringify([server,repo]),{path:'/keep'}]]}
window.fetch=async path=>{
 if(path==='/api/client')return Response.json({android:true,version:'test'})
 if(path==='/api/client/peers')return Response.json([server])
 if(path==='/api/client/workspace')return Response.json({theme:'dark',left:265,mid:375})
 if(offline)return new Response(null,{status:503})
 if(path==='/api/catalog/read')return Response.json({repositories:removed?[]:[repo],borg_version:'2'})
 if(path==='/api/client/draft?server=Hive')return Response.json(draft)
 throw Error('Unexpected request '+path)
}

async function test(){
 await access()
 await refresh()
 select(repo,server)
 const saved=JSON.stringify(snapshot(server))
 const revision=ui.revision
 for(const lost of [false,true,false]){
  offline=lost
  await refresh()
  if(ui.active!==server||ui.selected!==repo||tree.opened!==server||ui.revision!==revision)
   throw Error('Selection lost, offline='+offline)
  if(layout.theme!=='dark'||!saved.includes('/keep')||JSON.stringify(snapshot(server))!==saved)
   throw Error('Theme or draft lost')
 }
 await reconnect()
 removed=true
 await refresh()
 if(ui.selected)throw Error('Removed repository still selected')
}
function finish(result:string){document.title=result;document.body.textContent=result}
test().then(()=>finish('PASS'),e=>finish('FAIL '+e))
