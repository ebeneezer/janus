// SPDX-License-Identifier: GPL-3.0-or-later
export const modes={
	automatic:'Automatic',hive:'Janus Hive',letsencrypt:"Let's Encrypt",tailscale:'Tailscale',
	custom:'Custom ACME',existing:'Existing certificate'
}
export type Mode=keyof typeof modes
export function defaults(mode:Mode){
	return {mode,host:'',directory:'',fullchain:'',privkey:'',zone:'',terms:false}
}
type Settings=ReturnType<typeof defaults>
export type Report={
	settings:Settings
	has_token:boolean
	revision:string
	provider:string
	url:string
	expires:number
	renew:number
	status:string
}

function directory(value:string){
	try{
		return /^https:\/\/[^/?#@\s\\]+(\/[^?#\s\\]*)?$/.test(value)&&!!new URL(value).hostname
	}catch{return false}
}

export function issue(s:Settings,dns:boolean,token:string,stored:boolean){
	if(s.mode==='automatic'||s.mode==='hive'||s.mode==='tailscale')return ''
	const labels=s.host.split('.')
	if(labels.length<2||s.host.length>253||/^\d+$/.test(labels.at(-1)!)||
		labels.some(v=>!(/^[a-z0-9]([a-z0-9-]{0,61}[a-z0-9])?$/.test(v))))
		return 'Enter a fully qualified lowercase hostname.'
	if(s.mode==='existing')
		return s.fullchain.startsWith('/')&&s.privkey.startsWith('/')?'':'Enter both absolute paths.'
	if(s.mode==='custom'&&!directory(s.directory))
		return 'Use an HTTPS directory URL without credentials, query or fragment.'
	if(dns&&!/^[a-f0-9]{32}$/i.test(s.zone))return 'Enter a 32-digit hexadecimal zone ID.'
	if(dns&&(token?!/^[!-~]+$/.test(token):!stored))return 'Enter a restricted DNS token.'
	return s.terms?'':'Review and accept the certificate authority’s terms.'
}
