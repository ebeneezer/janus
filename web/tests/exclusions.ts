// SPDX-License-Identifier: GPL-3.0-or-later
import {mount,tick,unmount} from 'svelte'
import Tree from '../src/Tree.svelte'
import HostForm from '../src/HostForm.svelte'
import {tree} from '../src/servers.svelte'
import type {Host} from '../src/hostEdit'

export async function exclusions(send:(data:string)=>void){
 const target=document.createElement('div')
 document.body.append(target)
 const name='Hive'
 const server=mount(Tree,{target,props:{name}})
 const host={name,indexer:{enabled:false,interval_seconds:900},clients:{Alice:'127.0.0.1'},replicas:{two:'127.0.0.1:2'}} as Host
 tree.configure=name
 const form=mount(HostForm,{target,props:{current:{host,revision:'1'},busy:false}})
 const open=target.querySelector('details')!
 open.open=true
 const update=async(info:object)=>{
  send(JSON.stringify({names:[name],series:{Hive:'2'},exclusions:info}))
  await tick()
 }
 const rows=()=>[...target.querySelectorAll('[role=status]')]
 const stale={total:2,confirmed:1,pending:['Hive 2']}
 await update({other:stale})
 if(rows().length)throw Error('Wrong server')
 await update({Hive:stale})
 if(rows().length!==2||!rows().every(e=>e.textContent?.includes('1 of 2')&&e.textContent.includes('Hive 2')))
  throw Error('Missing exclusion status')
 await update({})
 if(rows().length||!open.open||!target.textContent?.includes('Alice'))throw Error('Lost editor state')
 await unmount(form)
 await unmount(server)
 tree.configure=''
 target.remove()
}
