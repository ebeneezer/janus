// SPDX-License-Identifier: GPL-3.0-or-later
// Only the public challenge is shown. The random proof stays in this tab.
export const consent=$state({code:'',waiting:false})
let nonce=''

async function status(signal:AbortSignal){
	const r=await fetch('/api/client/join/ready',{
		method:'POST',body:nonce,mode:'same-origin',redirect:'error',cache:'no-store',
		signal:AbortSignal.any([signal,AbortSignal.timeout(6000)])
	})
	if(r.status===409)return 'member'
	if(r.status===204)return 'ready'
	const code=await r.text()
	if(r.status!==202||!/^[0-9a-f]{16}$/.test(code))throw Error()
	consent.code=code
	return 'pending'
}

export async function identify(signal:AbortSignal){
	nonce=Array.from(crypto.getRandomValues(new Uint8Array(16)),b=>b.toString(16).padStart(2,'0')).join('')
	consent.code=''
	return await status(signal)==='member'
}

export async function permission(signal:AbortSignal){
	if(!consent.code)return ''
	consent.waiting=true
	try{
		const until=performance.now()+120000
		while(performance.now()<until){
			signal.throwIfAborted()
			const state=await status(signal)
			if(state==='ready')return nonce
			if(state==='member'){location.reload();break}
			await new Promise(resolve=>setTimeout(resolve,1250))
		}
		throw Error()
	}finally{consent.waiting=false}
}
