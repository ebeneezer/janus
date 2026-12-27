// SPDX-License-Identifier: GPL-3.0-or-later
import type {setup} from './joinPort'

export async function exercise(group:Element,{read,expect}:Awaited<ReturnType<typeof setup>>){
 const [camera,photo]=Array.from(group.querySelectorAll('button'))
 if(camera.textContent.trim()!=='Scan QR code'||photo.textContent.trim()!=='Choose QR photo')
  throw Error('Unexpected actions')
 camera.click()
 const permission=await read()
 const live=group.querySelector('dialog:modal')
 if(permission.path!=='/api/android/invitation'||permission.method!=='PUT'||!live?.contains(document.activeElement))
  throw Error('Scanner is not active')
 window.dispatchEvent(new Event('pagehide'))
 const cancel=await read()
 if(cancel.id!==permission.id||cancel.path||live.isConnected||!group.closest(':modal'))
  throw Error('Scanner cleanup')
 photo.click()
 await (await expect('android/photo'))(null)
 if(group.querySelector('small')||photo.disabled)throw Error('Picker cancellation')
 for(const [status,message] of [[409,'already'],[429,'busy'],[503,'fresh'],[200,'QR code accepted']] as const){
  photo.click()
  camera.click()
  await (await expect('android/photo'))('ticket')
  const respond=await expect('client/servers','POST','"ticket"')
  if(!camera.disabled||!photo.disabled)throw Error('Input still active')
  photo.click()
  await respond(status===200?'New':{error:'ticket'},status)
  const role=status===200?'status':'alert'
  if(status!==200&&(photo.disabled||camera.disabled)||group.textContent.includes('ticket')||
   !group.querySelector('[role='+role+']')?.textContent.includes(message))
   throw Error('Unexpected result '+status)
 }
}
