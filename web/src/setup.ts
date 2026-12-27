// SPDX-License-Identifier: GPL-3.0-or-later
export type Offer={first?:boolean,recovery:boolean,connect?:(signal:AbortSignal)=>Promise<number>}

export function takeSetup():Offer|undefined {
	const fragment=location.hash
	if(!fragment)return
	history.replaceState(null,'','/')
	const recovery=fragment.startsWith('#recover=')
	const first=fragment.startsWith("#first=")
	if(location.protocol!=='https:'||window!==window.top||!/^#(?:first|setup|recover)=[a-f0-9]{32}$/.test(fragment))return {first,recovery}
	const path=first?'/api/client/first':recovery?'/api/client/session':'/api/client/setup'
	let token=fragment.slice(fragment.indexOf('=')+1)
	return {
		first,recovery,
		async connect(signal){
			const body=token
			token=''
			const result=await fetch(path,{
				method:'POST',body,mode:'same-origin',credentials:'same-origin',
				cache:'no-store',redirect:'error',referrerPolicy:'same-origin',
				signal:AbortSignal.any([signal,AbortSignal.timeout(30000)])
			})
			if(result.status===503)token=body
			return result.status
		}
	}
}
