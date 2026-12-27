// SPDX-License-Identifier: GPL-3.0-or-later
const common={
 mode:'same-origin',credentials:'same-origin',cache:'no-store',redirect:'error'
} as const

// Only ask for this import's result. Never resend pixels or infer success from the list.
async function receipt(id:string,signal:AbortSignal){
 const end=performance.now()+32000
 let missing=0
 for(let delay=200;performance.now()<end;delay=Math.min(1500,delay*2)){
  signal.throwIfAborted()
  await new Promise(resolve=>setTimeout(resolve,delay))
  signal.throwIfAborted()
  const result=await fetch('/api/client/servers/qr',{
   ...common,headers:{'Janus-Import':id},
   signal:AbortSignal.any([signal,AbortSignal.timeout(3500)])
  }).catch(()=>null)
  if(!result||result.status===202)continue
  if(result.status===404&&++missing<5)continue
  if([200,401,403,409,422,429,503].includes(result.status))return result
  break
 }
}

export async function send(path:string,body:Uint8Array<ArrayBuffer>,signal:AbortSignal,add:boolean,proof?:string){
 const id=add?Array.from(crypto.getRandomValues(new Uint8Array(16)),x=>x.toString(16).padStart(2,'0')).join(''):''
 const headers=new Headers({'Content-Type':'application/octet-stream'})
 if(id)headers.set('Janus-Import',id)
 if(!add&&proof)headers.set("Janus-Join",proof)
 try{
  // Upload, QR decoding and the authenticated exchange have separate server deadlines.
  const response=await fetch(path,{...common,method:'POST',headers,body,
   signal:AbortSignal.any([signal,AbortSignal.timeout(add?45000:30000)])})
  if(add&&response.status===200)await response.clone().text()
  return response
 }catch{
  signal.throwIfAborted()
  if(id)return receipt(id,signal)
 }
}
