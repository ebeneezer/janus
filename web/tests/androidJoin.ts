// SPDX-License-Identifier: GPL-3.0-or-later
import {setup} from './joinPort'

async function test(){
 const {expect,ui,close}=await setup()
 function button(text:string){
  const match=Array.from(document.querySelectorAll('button')).find(b=>b.textContent.trim()===text)
  if(!match)throw Error('Missing '+text)
  return match
 }
 const camera=button('Scan QR code and join'),photo=button('Choose QR photo')
 function locked(busy:boolean){
  if([camera,photo,document.querySelector('input')!].some(b=>b.disabled!==busy))
   throw Error('Incorrect lock state')
 }
 const alert=()=>document.querySelector('[role=alert]')?.textContent
 camera.click()
 const deny=await expect('android/invitation','PUT')
 locked(true)
 photo.click()
 await deny(false)
 locked(false)
 for(const error of ['No QR code found.',null]){
  photo.click()
  photo.click()
  camera.click()
  const reply=await expect('android/photo')
  locked(true)
  await reply(error?{error}:null)
  locked(false)
  if(alert()!==(error??undefined))throw Error('Error or cancel')
 }
 photo.click()
 await (await expect('android/photo'))('ticket')
 const join=await expect('client/join','POST','"ticket"')
 locked(true)
 camera.click()
 photo.click()
 await join(null,204)
 const refresh=await expect('client','GET')
 locked(true)
 await refresh(ui.client)
 await (await expect('client/peers','GET'))(['Hive'])
 await (await expect('client/workspace','GET'))(null)
 const query=JSON.stringify({server:'Hive',view:'repositories'})
 await (await expect('catalog/read','POST',query))({repositories:['Photos'],borg_version:'2'})
 await (await expect('client/draft?server=Hive','GET'))(null)
 if(ui.repos[0]?.name!=='Photos'||!ui.online||ui.error)throw Error('Catalog refresh')
 locked(false)
 photo.click()
 await close()
}
function finish(result:string){document.body.textContent=document.title=result}
test().then(()=>finish('PASS'),e=>finish('FAIL '+e))
