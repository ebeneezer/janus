// SPDX-License-Identifier: GPL-3.0-or-later
import {checkHeader,checkSize} from './joinSize'
import {submit} from './joinPixels'
import {JoinError,noCode,type QrRequest} from './joinUpload'

export const formats=['image/png','image/jpeg','image/webp']

export async function clipboard(){
 try{
  for(const item of await navigator.clipboard.read()){
   const mime=formats.find(type=>item.types.includes(type))
   if(mime)return await item.getType(mime)
  }
 }catch{
  throw new JoinError('Clipboard unavailable. Paste with Ctrl+V or ⌘V, or choose an image.')
 }
 throw new JoinError('Copy a PNG, JPEG or WebP image first.')
}

export async function photo(file:Blob|undefined,request:QrRequest){
 const {signal}=request
 if(!file||!formats.includes(file.type))throw new JoinError('Use a PNG, JPEG or WebP image.')
 if(file.size>20*1024*1024)throw new JoinError('File too large. Crop the image to the QR code.')
 await checkHeader(file)
 signal.throwIfAborted()
 const bitmap=await createImageBitmap(file)
 let result
 try{
  signal.throwIfAborted()
  checkSize(bitmap.width,bitmap.height)
  result=submit(document.createElement('canvas'),bitmap,request)
 }finally{bitmap.close()}
 if(!await result)throw noCode(request)
}
