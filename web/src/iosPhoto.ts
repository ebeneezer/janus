// SPDX-License-Identifier: GPL-3.0-or-later
type Ticket={key:string,server:string,address:string}

// Invoke the platform camera from the original user gesture.
export async function photograph():Promise<Ticket|{error:string}|null>{
 const file=await new Promise<File|undefined>(resolve=>{
  const input=document.createElement('input')
  input.type='file'
  input.accept='image/*'
  input.capture='environment'
  input.oncancel=()=>resolve(undefined)
  input.onchange=()=>resolve(input.files?.[0])
  input.click()
 })
 if(!file)return null
 if(file.size>32_000_000||!file.type.startsWith('image/'))throw Error()
 const image=await createImageBitmap(file)
 const canvas=document.createElement('canvas')
 try{
  const scale=Math.min(1,2400/Math.max(image.width,image.height))
  const w=canvas.width=Math.round(image.width*scale)
  const h=canvas.height=Math.round(image.height*scale)
  const ctx=canvas.getContext('2d')
  if(!ctx||Math.min(w,h)<40)throw Error()
  ctx.drawImage(image,0,0,w,h)
  const rgba=ctx.getImageData(0,0,w,h).data
  const body=new Uint8Array(w*h+4)
  const size=new DataView(body.buffer)
  size.setUint16(0,w)
  size.setUint16(2,h)
  for(let i=0,p=4;i<rgba.length;i+=4)
   body[p++]=(rgba[i]*77+rgba[i+1]*150+rgba[i+2]*29)>>8
  const res=await fetch('/api/ios/invitation',{method:'POST',body,cache:'no-store',signal:AbortSignal.timeout(30000)})
  if(!res.ok)throw Error()
  return res.json()
 }finally{
  image.close()
  canvas.width=canvas.height=0
 }
}
