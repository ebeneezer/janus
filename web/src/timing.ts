// SPDX-License-Identifier: GPL-3.0-or-later
import {describe} from './calendar'
import type {Plan} from './tasks'
export function timing(t:Plan){
	const start=t.start_ms?new Date(t.start_ms).toLocaleString():'Immediately'
	if(t.calendar)return start+" · then "+describe(t.calendar)
	const n=t.interval_minutes
	if(!n)return start
	const unit=[10080,1440,60,1].find(x=>n%x===0)!
	const label=({10080:'week',1440:'day',60:'hour',1:'minute'} as Record<number,string>)[unit]
	return start+' · Every '+(n===unit?label:n/unit+' '+label+'s')
}
