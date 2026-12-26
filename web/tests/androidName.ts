// SPDX-License-Identifier: GPL-3.0-or-later
import {mount} from 'svelte'

async function test(){
 Object.defineProperty(window,'origin',{value:'https://appassets.androidplatform.net'})
 const {default:Card}=await import('../src/ClientCard.svelte')
 const {ui}=await import('../src/state.svelte')
 const {port1,port2}=new MessageChannel()
 window.dispatchEvent(new MessageEvent('message',{data:'test',ports:[port1]}))
 ui.client={android:true,profile:'client',version:'test',host:'Office phone'}
 ui.loading=false
 ui.online=true
 const renamed='München <b>& 📱'
 let count=0
 port2.onmessage=e=>{
  const {path,id}=JSON.parse(e.data)
  if(path==='/api/telemetry')port2.postMessage(JSON.stringify([id,200,'null']))
  else if(path==='/api/client'){
   const data=JSON.stringify({...ui.client,host:renamed})
   port2.postMessage(JSON.stringify([id,++count===1?200:503,data]))
  }else throw Error('Unexpected request '+path)
 }
 function reply(){
  return new Promise<void>((done,fail)=>{
   const deadline=setTimeout(()=>fail(Error('No reply')),2000)
   port1.addEventListener('message',()=>{clearTimeout(deadline);setTimeout(done,0)},{once:true})
  })
 }
 mount(Card,{target:document.body})
 await reply()
 const title=()=>document.querySelector('.client-card .crop')?.textContent
 if(title()!=='Office phone')throw Error('Initial title')
 for(const expected of [1,2]){
  document.dispatchEvent(new Event('visibilitychange'))
  await reply()
  if(count!==expected||title()!==renamed||ui.error||!ui.online)throw Error('Invalid title after resume')
 }
}
function finish(result:string){document.body.textContent=document.title=result}
test().then(()=>finish('PASS'),e=>finish('FAIL '+e))
