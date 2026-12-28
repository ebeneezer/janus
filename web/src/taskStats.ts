// SPDX-License-Identifier: GPL-3.0-or-later
import type {Header} from './tasks'
import type {Run} from './runs.svelte'
import {runChanges} from './runStatus'
import {files,amount,fileRate} from './amounts'

const fmt=new Intl.NumberFormat(undefined,{minimumFractionDigits:2,maximumFractionDigits:2})
export function percent(r?:Run){
 if(!r)return null
 if(r.state==='complete'||r.state==='waiting'&&r.elapsed&&r.total===r.bytes)return 100
 return r.total?Math.min(99,Math.floor(100*(r.bytes??0)/r.total)):null
}
export const speed=(r:Run)=>r.average??(r.elapsed&&r.bytes!=null?r.bytes*1000/r.elapsed:undefined)
export const perSecond=(r:Run)=>r.elapsed&&r.files!=null?r.files*1000/r.elapsed:r.files_per_second
export function caption(row:Header,r?:Run){
 const list=row.repos?.join(', ')||(row.kind==='backup'?row.destination:'')
 const tags=[]
 const size=runChanges(row,r)?r?.bytes:r?.total||row.planned
 if(size!=null)tags.push(amount(size))
 else if(r?.bytes)tags.push(amount(r.bytes))
 else tags.push('— MB')
 const rate=r&&speed(r)
 const fps=r&&perSecond(r)
 if(r?.files!=null)tags.push(files(r.files))
 const out=[[row.server,list].filter(Boolean).join("  ·  "),tags.map(t=>t.replace(" "," ")).join("  ·  ")]
 if(rate!=null)out.push('Ø '+fmt.format(rate/1e6)+' MB/s')
 if(fps!=null)out.push(fileRate(fps)+' files/s')
 return out
}

export function countdown(r:Run|undefined,show:(s:string)=>void){
 if(r?.state!=='running'||r.stopping||r.waiting_for_repo||!r.total||!r.bytes||r.bytes>=r.total||!r.rate){
  show('—')
  return
 }
 const rate=speed(r)
 if(!rate||rate<=0){show('—');return}
 const start=performance.now(),left=(r.total-r.bytes)/rate
 function tick(){
  const age=(performance.now()-start)/1000
  if(age>=5){show('—');return}
  const s=Math.max(1,Math.ceil(left-age))
  const time=[Math.floor(s/3600),Math.floor(s/60)%60,s%60]
  show(time.map(n=>String(n).padStart(2,'0')).join(':'))
 }
 tick()
 const timer=setInterval(tick,1000)
 return ()=>clearInterval(timer)
}
