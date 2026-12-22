// SPDX-License-Identifier: GPL-3.0-or-later
import {parseCron,label} from './cron'
export function describeField(i:number,ns:number[]){
	if(!ns.length)return 'Any'
	const sorted=[...ns].sort((a,b)=>a-b)
	if(i===4&&sorted.join()==='0,6')return 'Weekend'
	const [a,second]=sorted,b=sorted.at(-1)!
	if(!i&&!a&&second&&second*ns.length===60&&sorted.every((n,k)=>n===k*second))
		return 'Every '+second+' min'
	if(b-a===ns.length-1&&ns.length>2)return label(i,a)+'–'+label(i,b)
	if(ns.length>3)return ns.length+' selected'
	return sorted.map(n=>label(i,n)).join(', ')
}
export function describeCron(expression:string){
	const fields=parseCron(expression)
	if(!fields)return expression
	const [m,h,d,months,w]=fields
	const text=(i:number)=>describeField(i,fields[i])
	const minute=text(0)
	const times=m.length===1&&m[0]===0&&!h.length?'Every hour':m.length*h.length>0&&m.length*h.length<=4
		?h.flatMap(n=>m.map(v=>label(1,n)+':'+label(0,v))).join(', ')
		:[!m.length?'Every minute':minute.startsWith('Every')?minute:(m.length===1?'Minute ':'Minutes ')+minute,
			h.length?'Hours '+text(1):''].filter(Boolean).join(' · ')
	const day=[d.length?'Day '+text(2):'',w.length?text(4):''].filter(Boolean).join(' or ')
	return [times,day,months.length?text(3):''].filter(Boolean).join(' · ')
}
