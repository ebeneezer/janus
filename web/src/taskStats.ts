// SPDX-License-Identifier: GPL-3.0-or-later
import type {Header} from './tasks'
import type {Run} from './runs.svelte'
import {files} from './amounts'

const fmt=new Intl.NumberFormat(undefined,{minimumFractionDigits:2,maximumFractionDigits:2})
export const mb=(n=0)=>n>0&&n<10000?'<0.01 MB':fmt.format(n/1e6)+' MB'
export function percent(r?:Run){
 if(!r)return null
 if(r.state==='complete'||r.state==='waiting'&&r.elapsed&&r.total===r.bytes)return 100
 return r.total?Math.min(99,Math.floor(100*(r.bytes??0)/r.total)):null
}
export const speed=(r:Run)=>r.average??(r.elapsed&&r.bytes!=null?r.bytes*1000/r.elapsed:undefined)
export const perSecond=(r:Run)=>r.elapsed&&r.files!=null?r.files*1000/r.elapsed:r.files_per_second
export function caption(row:Header,r?:Run){
 const list=row.repos?.join(', ')||(row.kind==='backup'?row.destination:'')
 const tags=[row.server,list]
 const size=r?.total||row.planned
 if(size!=null)tags.push(mb(size))
 else if(r?.bytes)tags.push(mb(r.bytes))
 else tags.push('— MB')
 const rate=r&&speed(r)
 const fps=r&&perSecond(r)
 if(r?.files!=null)tags.push(files(r.files))
 if(rate!=null)tags.push('Ø '+fmt.format(rate/1048576)+' MiB/s')
 if(fps!=null)tags.push(fmt.format(fps)+' files/s')
 return tags.filter(Boolean).join('  ·  ')
}
