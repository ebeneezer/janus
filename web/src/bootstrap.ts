// SPDX-License-Identifier: GPL-3.0-or-later
// The installer embeds this browser-only module verbatim in its private page.
;(()=>{
 const link=document.querySelector('#open')
 if(!(link instanceof HTMLAnchorElement)||window!==window.top)return
 const target=link.href
 const deadline=Date.now()+600000
 function check(){
  if(document.hidden||Date.now()>=deadline)return
  const probe=new Image()
  probe.referrerPolicy='no-referrer'
  probe.onload=()=>{
   if(!document.hidden&&Date.now()<deadline)location.replace(target)
  }
  probe.src=new URL('/assets/janus-app-icon-256.png',target).href
 }
 window.addEventListener('focus',check)
 document.addEventListener('visibilitychange',check)
 check()
})()
