// SPDX-License-Identifier: GPL-3.0-or-later
import {mount,unmount} from 'svelte'
import TaskProgress from '../src/TaskProgress.svelte'
import type {Run} from '../src/runs.svelte'

async function test(){
 const target=document.body
 const names:[number,string][]=Array.from({length:4},(_,i)=>[i,'File '+i])
 for(const chart of [[12000000,15000000],[15000000],[0,15000000],[]]){
  const r:Run={state:'running',chart,range:[2000000,27000000],recent:names}
  const view=mount(TaskProgress,{target,props:{r}})
  const line=target.querySelector('polyline')
  const pts=line?.points
  if(!chart.length){
   if(line)throw Error('Missing samples')
  }else if(!pts||pts.length!==2||pts[0].x!==0||pts[1].x!==140||
   Math.abs(pts[0].y-(31-28*chart[0]/15000000))>.01)throw Error('Wrong start '+line?.getAttribute('points'))
  const rates=target.querySelector('.task-rates')?.textContent
  if(!rates?.includes('Min 2 MB/s')||!rates.includes('Max 27 MB/s'))throw Error('Range '+rates)
  if(target.querySelectorAll('[role=listitem]').length!==4)throw Error('File count')
  await unmount(view)
 }
}
test().then(()=>document.title='PASS',e=>document.title='FAIL '+e)
