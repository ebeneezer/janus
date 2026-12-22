// SPDX-License-Identifier: GPL-3.0-or-later
import {describeCron} from './cronText'
import {parseCron} from './cron'
import type {Draft} from './drafts.svelte'
export type Rule='interval'|'weekdays'|'monthly'|'cron'
export type Calendar={zone:string}&(
	{kind:'weekdays',days:number[],at:string}|
	{kind:'monthly',days:number[],every:number,at:string}|
	{kind:'cron',expression:string})
export const zone=Intl.DateTimeFormat().resolvedOptions().timeZone
export const labels=['Mon','Tue','Wed','Thu','Fri','Sat','Sun']
export const initial=()=>({rule:'interval' as Rule,week:[] as number[],dates:[] as number[],months:1,
	at:'',zone,expression:''})
export function calendar(d:Draft):Calendar|undefined{
	const kind=d.rule,zone=d.zone
	if(!d.repeat||kind==='interval')return
	if(kind==='cron'){
		if(!parseCron(d.expression))throw Error('Check the five Cron fields.')
		return {kind,zone,expression:d.expression.trim()}
	}
	const days=[...(kind==='weekdays'?d.week:d.dates)].sort((a,b)=>a-b)
	if(!days.length)throw Error(kind==='weekdays'?'Choose at least one weekday.':'Choose at least one day of the month.')
	const at=d.at
	if(kind==='monthly'&&(!Number.isInteger(d.months)||d.months<1||d.months>1200))
		throw Error('Choose a monthly interval from 1 to 1200.')
	if(!at)throw Error('Choose a time.')
	return kind==='weekdays'?{kind,zone,days,at}:{kind,zone,days,at,every:d.months}
}
export function describe(c:Calendar){
	if(c.kind==='cron')return describeCron(c.expression)+' · '+c.zone
	const text=c.kind==='monthly'
		?(c.every===1?'Monthly':'Every '+c.every+' months')+' on '+c.days.join(', ')
		:c.days.length===7?'Every day':c.days.map(d=>labels[d-1]).join(', ')
	return text+' at '+c.at+' · '+c.zone
}
