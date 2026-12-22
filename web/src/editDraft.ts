// SPDX-License-Identifier: GPL-3.0-or-later
import {initial} from './calendar'
import type {Draft} from './drafts.svelte'
import type {Task} from './tasks'

export function editDraft(t:Task):Draft{
	const c=t.calendar,n=t.interval_minutes??0
	const unit=n?[10080,1440,60,1].find(x=>n%x===0)!:1440
	const start=t.start_ms?new Date(t.start_ms):null
	const a=t.action
	const d:Draft={...initial(),name:t.name||"",delay:!!start,repeat:!!(c||n),unit,every:n?n/unit:1,
		path:a.kind==='restore'?a.target:a.paths.join('\n'),
		start:start?new Date(+start-start.getTimezoneOffset()*60000).toISOString().slice(0,16):''}
	if(c){
		d.zone=c.zone
		d.rule=c.kind
		if(c.kind==='cron')d.expression=c.expression
		else{
			d.at=c.at
			if(c.kind==='weekdays')d.week=[...c.days]
			else{d.dates=[...c.days];d.months=c.every}
		}
	}
	return d
}
