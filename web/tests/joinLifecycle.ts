// SPDX-License-Identifier: GPL-3.0-or-later
import {mount,unmount} from 'svelte'
import App from '../src/App.svelte'
import {assert,wait} from './joinQr.fixture'

// A server event can arrive before the join response rotates the cookie.
// On a fresh client it must never replace the scanner during enrollment.
async function test(){
 let feeds=0
 class Source extends EventSource{
  constructor(path:string){
   super(path)
   if(path==='/api/client/peers/events')feeds++
   this.close()
  }
 }
 window.EventSource=Source
 window.fetch=async url=>{
  if(url==='/api/client')return Response.json({version:'fixture',profile:'client'})
  if(url==='/api/client/peers')return Response.json([])
  return Response.json(null)
 }
 const target=document.createElement('div')
 document.body.append(target)
 const app=mount(App,{target})
 await wait(target,()=>!!target.querySelector('main.join'))
 assert(feeds===0,'Subscription raced the initial join')
 await unmount(app)
}
test().then(()=>document.title='PASS',e=>document.title='FAIL '+e)
