// SPDX-License-Identifier: GPL-3.0-or-later
import {mount,unmount} from 'svelte'
import Record from '../src/Record.svelte'
import {activity,type Run} from '../src/runs.svelte'

const frame=()=>new Promise(requestAnimationFrame)
async function settle(){await frame();await frame();await frame()}
async function test(){
 const row={id:'a',kind:'backup' as const,count:1,server:'Hive',start_ms:null,interval_minutes:null}

 const run:Run={state:'running',files:999,total:100000,average:13500000,compression:1.1}
 activity.rows={'Hive:a':run}
 const record=mount(Record,{target:document.body,props:{row}})
 const card=document.querySelector('article')!
 const belt=()=>card.querySelector('.belt')!
 const anim=()=>belt().getAnimations()[0]
 card.style.width='900px'
 await settle()
 if(anim())throw Error('Fits')
 if(!belt().querySelector('svg[aria-label=Compression]')||!belt().textContent?.match(/1[.,]10/))throw Error('Factor')
 card.style.width=belt().getBoundingClientRect().width+25+'px'
 await settle()
 const a=anim()
 if(!a)throw Error('No overflow motion')
 a.pause()
 a.currentTime=5300
 activity.rows['Hive:a']={...run,files:1}
 await settle()
 if(anim()!==a)throw Error('Shorter text')
 card.style.width='1200px'
 await settle()
 if(anim()!==a)throw Error('Resize')
 const spans=belt().querySelectorAll('span')
 const x=(i:number)=>spans[i].getBoundingClientRect().left
 const period=Number(a.effect!.getTiming().duration)
 a.currentTime=period-1
 const end=x(1)
 if(x(spans.length-1)+x(1)-x(0)<card.getBoundingClientRect().right-13)throw Error('Gap')
 a.currentTime=period+1
 if(Math.abs(x(0)-end)>1)throw Error('Loop jumped')
 activity.rows={}
 await settle()
 activity.rows={'Hive:a':run}
 await settle()
 activity.rows['Hive:a']={...run,compression:undefined}
 await settle()
 if(belt().querySelector('svg'))throw Error('Off')
 if(anim())throw Error('Next run')
 await unmount(record)
}
test().then(()=>document.title='PASS',e=>document.title='FAIL '+e)
