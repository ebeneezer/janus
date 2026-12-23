// SPDX-License-Identifier: GPL-3.0-or-later
import {request} from './api'
import {tree} from './servers.svelte'
import {ui} from './state.svelte'
import {refresh} from './refresh'
export function observe(){
 const timer=setInterval(async()=>{
  if(ui.busy||ui.loading||tree.configure)return
  const names=await request<string[]>('client/peers').catch(()=>null)
  if(names?.some(name=>!tree.all.some(h=>h.name===name)))await refresh()
 },10000)
 return ()=>clearInterval(timer)
}
