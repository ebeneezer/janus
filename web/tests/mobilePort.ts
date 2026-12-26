// SPDX-License-Identifier: GPL-3.0-or-later
import {handshake} from '../src/mobilePort'
import {local} from '../src/transport'
import {localEvents} from '../src/events'

const {port1,port2}=new MessageChannel()
const client=handshake("secret")
const offer=(data:string,port:MessagePort)=>window.dispatchEvent(new MessageEvent("message",{data,ports:[port]}))
offer("invalid",new MessageChannel().port1)
offer("secret",port1)
offer("secret",new MessageChannel().port1)
const read=()=>new Promise<string>(resolve=>{
 port2.onmessage=e=>{port2.onmessage=null;resolve(e.data)}
})
function check(ok:boolean){if(!ok)throw Error('Port mismatch')}
async function test(){
 const pixels=new Uint8Array(1280*1280)
 pixels[42]=255
 const result=local(client,'/api/android/invitation',{method:'POST',body:pixels})
 const frame=JSON.parse(await read())
 const bytes=atob(frame.body)
 check(frame.binary&&bytes.length===pixels.length&&bytes.charCodeAt(42)===255)
 port2.postMessage(JSON.stringify([frame.id,200,'"ticket"']))
 check(await (await result).json()==='ticket')
 const feed=localEvents(client,'/api/client/peers/events')
 const incoming=new Promise<string>(resolve=>feed.onmessage=e=>resolve(e.data))
 const stream=JSON.parse(await read())
 const ac=new AbortController()
 const request=local(client,'/api/client/workspace',{signal:ac.signal}).catch(e=>e.name)
 const pending=JSON.parse(await read())
 ac.abort()
 check(await request==='AbortError')
 check(await read()===JSON.stringify({id:pending.id}))
 port2.postMessage(JSON.stringify([stream.id,1,'snapshot']))
 check(await incoming==='snapshot')
 feed.close()
 check(await read()===JSON.stringify({id:stream.id}))
}
function finish(result:string){document.body.textContent=document.title=result}
test().then(()=>finish('PASS'),e=>finish('FAIL '+e))
