// SPDX-License-Identifier: GPL-3.0-or-later
import {tick} from 'svelte'
import {setup} from './joinPort'
import {exercise} from './serverQr'
import '../src/palette.css'
import '../src/layout.css'
import '../src/controls.css'
import '../src/responsive.css'

async function test(){
 const port=await setup(true)
 const {ui,read,reply}=port
 const {tree}=await import('../src/servers.svelte')
 const {observe}=await import('../src/discovery')
 const section=()=>document.querySelector('[aria-label="Add server by QR"]')
 if(section())throw Error('Visible before enrollment')
 ui.online=true
 ui.selected='Photos'
 ui.active=tree.opened='Hive'
 ui.query='keep'
 tree.all=[{name:'Hive',host:'host',port:1,schema_version:1,borg_version:'2'}]
 await tick()
 const group=section()
 if(!group||group.querySelector('input'))throw Error('Missing or manual QR controls')
 if(location.search==='?preview')return
 const {draftFor}=await import('../src/drafts.svelte')
 const {layout}=await import('../src/layout.svelte')
 draftFor('Hive','Photos').path='/unsaved'
 layout.left=357
 const stop=observe()
 const feed=await read()
 if(feed.path!=='/api/client/peers/events')throw Error('Missing peer stream')
 await exercise(group,port)
 if(!group.textContent.includes('New will appear')||group.querySelector('button'))throw Error('Missing notice')
 await reply(feed.id)({names:['Hive','New'],series:{Hive:'2'}},1)
 if(draftFor('Hive','Photos').path!=='/unsaved'||layout.left!==357)throw Error('Workspace lost')
 if(tree.all[1]?.name!=='New'||ui.active!=='Hive'||tree.opened!=='Hive'||
    ui.selected!=='Photos'||ui.query!=='keep'||ui.settings||ui.error||ui.revision)
  throw Error('Lost selection or missing server')
 if(!group.textContent.includes('New is in Servers'))throw Error('Missing name')
 group.querySelectorAll('button')[1].click()
 await port.close()
 stop()
 finish('PASS')
}
function finish(result:string){document.body.textContent=document.title=result}
test().catch(e=>finish('FAIL '+e))
