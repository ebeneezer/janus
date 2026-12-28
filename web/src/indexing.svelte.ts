// SPDX-License-Identifier: GPL-3.0-or-later
import {reason,type Failure} from './repoWarning'
type Report={result?:Failure,stage:'checking'|'ready'|'retry',checked_ms?:number,published_ms?:number}
export type Indexer={enabled:boolean,interval_seconds:number,remaining_ms?:number,repositories:Record<string,Report>}
export const progress=$state<{server:string,info?:Indexer}>({server:''})

export function details(row?:Report){
	if(!row)return ''
	if(row.stage==='checking')return 'Checking Borg for changes'
	if(row.stage==='retry')return reason(row.result)
	return row.checked_ms?'Catalog checked '+new Date(row.checked_ms).toLocaleString():''
}
