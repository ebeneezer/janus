// SPDX-License-Identifier: GPL-3.0-or-later
import type {BrowserAccess} from './state.svelte'

export type Reference=Omit<BrowserAccess,'id'>
const errors:Record<number,string>={
	409:'Open the private setup link from the installer or scan the installation QR code.',
	410:'Request declined or expired.',
	429:'Too many pending requests. Try again later.',
	503:'No Hive server is reachable. Check the connection.'
}

export async function ask(signal:AbortSignal,show:(reference:Reference)=>void){
	const deadline=Date.now()+120000
	function post(action:string,body?:string){
		const timeout=Math.min(12000,deadline-Date.now())
		if(timeout<=0)throw Error()
		return fetch('/api/client/browser/'+action,{
			method:'POST',body,cache:'no-store',redirect:'error',signal:AbortSignal.any([signal,AbortSignal.timeout(timeout)])
		})
	}
	try{
		const response=await post('request')
		if(response.status!==200)return errors[response.status]??'Could not request access.'
		const {code,client,peer,token}=await response.json()
		if(![code,client,peer,token].every(value=>typeof value==='string'&&value))throw Error()
		show({code,client,peer})
		while(!signal.aborted&&deadline>Date.now()){
			await new Promise(resolve=>setTimeout(resolve,1000))
			const result=await post('result',token)
			if(signal.aborted)return ""
			if(result.status===204){location.reload();return ''}
			if(result.status!==202)return errors[result.status]??'Could not check the request.'
		}
	}catch{
		if(Date.now()<deadline)return 'Could not reach this client. Try again.'
	}
	return errors[410]
}
