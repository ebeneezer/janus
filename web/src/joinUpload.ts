// SPDX-License-Identifier: GPL-3.0-or-later
export class JoinError extends Error {}

const failures:Record<number,string>={
 422:'Use one complete Janus invitation QR code with its white border.',
 429:'Another join is in progress. Try again shortly.',
 503:'Could not join. Check the server connection or use a fresh invitation.'
}

export async function upload(canvas:HTMLCanvasElement,body:Uint8Array<ArrayBuffer>,signal:AbortSignal){
 signal.throwIfAborted()
 const {width,height}=canvas
 const path='/api/client/join/qr?width='+width+'&height='+height
 const response=await fetch(path,{
  method:'POST',body,mode:'same-origin',credentials:'same-origin',
  cache:'no-store',redirect:'error',headers:{'Content-Type':'application/octet-stream'},
  signal:AbortSignal.any([signal,AbortSignal.timeout(30000)])
 }).catch(()=>{throw new JoinError('Connection lost. Reload Janus to check membership.')})
 signal.throwIfAborted()
 const status=response.status
 if([204,401,403,409].includes(status))return true
 if(status===422)return false
 throw new JoinError(failures[status]??'Could not read the invitation. Try another image.')
}

export function noCode(){
 return new JoinError(failures[422])
}
