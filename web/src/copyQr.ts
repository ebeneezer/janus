// SPDX-License-Identifier: GPL-3.0-or-later
import {encode} from 'uqr'
import {inviteBytes} from './inviteBytes'

export function supportsImage(){
 return typeof ClipboardItem!=='undefined'&&typeof navigator.clipboard?.write==='function'
  &&(typeof ClipboardItem.supports!=='function'||ClipboardItem.supports('image/png'))
}

export function copyQr(ticket:string){
 const {size,data}=encode(inviteBytes(ticket),{border:4,ecc:'M'})
 const canvas=document.createElement('canvas')
 const scale=8
 canvas.width=canvas.height=size*scale
 const ctx=canvas.getContext('2d')!
 ctx.fillStyle='white'
 ctx.fillRect(0,0,canvas.width,canvas.height)
 ctx.fillStyle='black'
 data.forEach((row,y)=>row.forEach((v,x)=>{
  if(v)ctx.fillRect(x*scale,y*scale,scale,scale)
 }))
 const png=new Promise<Blob>((resolve,reject)=>{
  canvas.toBlob(blob=>blob?resolve(blob):reject(Error()),'image/png')
 })
 return navigator.clipboard.write([new ClipboardItem({'image/png':png})])
}
