// SPDX-License-Identifier: GPL-3.0-or-later
import type {Header} from './tasks'
import type {Run} from './runs.svelte'

export function runChanges(row:Header,r?:Run){
 if(row.disabled||!r?.changes?.count||r.stopping)return
 if(r.state==='complete'||r.state==='waiting'&&r.due)return r.changes
}

export function status(row:Header,r?:Run){
 if(row.disabled)return 'Disabled'
 if(!r)return 'Defined'
 if(r.stopping)return 'Stopping…'
 if(r.state==='running'&&r.waiting_for_repo)return 'Repo Busy'
 if(row.kind==='backup'&&r.state==='running'&&r.total)return r.bytes===r.total?'Saving archive…':'Sending backup…'
 if(r.state==='running'&&!r.bytes)return r.total?'Reading archive…':'Preparing…'
 const changes=runChanges(row,r)
 if(r.state==='waiting'&&r.due){
  const next='Waiting · '+new Date(r.due).toLocaleString()
  return changes?next+(changes.devices?' · Device nodes skipped':' · Last backup had warnings'):next
 }
 if(changes)return changes.devices?'Device nodes not restored':'Completed with warnings'
 return r.state[0].toUpperCase()+r.state.slice(1)
}
