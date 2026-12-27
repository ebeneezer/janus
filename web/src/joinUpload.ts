// SPDX-License-Identifier: GPL-3.0-or-later
import {send} from './joinReceipt'
export class JoinError extends Error {}
export type QrRequest={signal:AbortSignal,add:boolean,name?:string,sending:()=>void}

const joinErrors:Record<number,string>={
 422:'Use one complete Janus invitation QR code with its white border.',
 429:'Another join is in progress. Try again shortly.',
 503:'Could not join. Check the server connection or use a fresh invitation.'
}
const expired='Browser access expired. Reopen Janus to request access.'
const addErrors:Record<number,string>={
 401:expired,403:expired,
 409:'Server already enrolled or code invalid. Use the first QR code from a new server.',
 422:'Use one complete server QR code with its white border.',
 429:'Another request is in progress. Try again shortly.',
 503:'Could not verify or add the server. Check its connection and QR code.'
}

export function noCode({add}:QrRequest){
 return new JoinError((add?addErrors:joinErrors)[422])
}

export async function upload(canvas:HTMLCanvasElement,body:Uint8Array<ArrayBuffer>,request:QrRequest){
 const {signal,add}=request
 signal.throwIfAborted()
 const {width,height}=canvas
 const path='/api/client/'+(add?'servers':'join')+'/qr?width='+width+'&height='+height
 request.sending()
 const reply=await send(path,body,signal,add)
 if(!reply)throw new JoinError(add?'No confirmation received. Check the server list before trying again.':
  'Connection lost. Reload Janus to check membership.')
 signal.throwIfAborted()
 const {status}=reply
 if(add&&status===200){
  const name=await reply.json().catch(()=>null)
  if(typeof name==='string'&&name){request.name=name;return true}
 }
 if(!add&&[204,409].includes(status))return true
 if(!add&&[401,403].includes(status))throw new JoinError("Join request denied. Reload Janus.")
 if(status===422)return false
 throw new JoinError(add?addErrors[status]??'Could not add the server.':
  joinErrors[status]??'Could not read the invitation. Try another image.')
}
