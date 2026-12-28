// SPDX-License-Identifier: GPL-3.0-or-later
import {flush} from './layout.svelte'
import {request} from './api'

const path='android/update'
export const update=$state({seconds:300,build:0,ready:0,busy:false,message:''})

export async function check(manual=false){
 if(update.busy||!manual&&document.hidden)return
 update.busy=true
 if(manual)update.message=''
 try{
  if(!update.build)update.build=await request<number>(path)
  update.ready=await request<number>(path,'POST',manual?'check':'auto',90000)
  update.message=manual&&!update.ready?'Janus is up to date.':''
 }catch{
  if(manual)update.message='Update check failed. Check your connection and try again.'
 }finally{update.busy=false}
}

export async function install(){
 if(!update.ready||update.busy)return
 update.busy=true
 try{
  await flush()
  await request<number>(path,'POST',{install:update.ready},90000)
  update.message='Confirm installation in Android. If needed, open the verified APK in Downloads.'
 }catch{update.message='Could not open the installer. Try again.'}
 finally{update.busy=false}
}

const intervalPath='client/update-interval'
let pending:Promise<number>|undefined
export function interval(seconds?:number){
 if(seconds===undefined&&pending)return pending
 const result=request<number>(intervalPath,seconds===undefined?'GET':'PUT',seconds)
 pending=result
 return result.then(value=>{
  if(pending===result)update.seconds=value
  return value
 }).finally(()=>{if(pending===result)pending=undefined})
}
