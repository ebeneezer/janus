// SPDX-License-Identifier: GPL-3.0-or-later
function decode(s:string){
 const raw=atob(s.replaceAll('-','+').replaceAll('_','/'))
 if(btoa(raw).replaceAll('+','-').replaceAll('/','_').replace(/=+$/,'')!==s)throw Error()
 return Uint8Array.from(raw,c=>c.charCodeAt(0))
}
function field(s:string){
 const bytes=new TextEncoder().encode(s)
 if(bytes.length>255)throw Error()
 return [bytes.length,...bytes]
}
function socket(addr:string){
 const [,ip,p]=/^(\[[\da-fA-F:.]+\]|[\d.]+):([1-9]\d{0,4})$/.exec(addr)!
 const host=new URL('https://'+addr).hostname
 const port=[+p>>8,+p&255]
 if(ip.startsWith('[')){
  const [left,right]=host.slice(1,-1).split('::')
  const words=(s:string)=>s?s.split(':').map(v=>parseInt(v,16)):[]
  const a=words(left),b=words(right)
  return [6,...[...a,...Array(8-a.length-b.length).fill(0),...b].flatMap(w=>[w>>8,w&255]),...port]
 }
 if(host!==ip)throw Error()
 return [4,...ip.split('.').map(Number),...port]
}

export function inviteBytes(ticket:string){
 try{
  const json=new TextDecoder('utf-8',{fatal:true}).decode(decode(ticket))
  const t:Record<string,string>=JSON.parse(json)
  const {server,host,addr,ca,code,...extra}=t
  if(Object.keys(extra).length||JSON.stringify(t)!==json||!server||
   Object.values(t).some(v=>typeof v!=='string'||!v||/[\ud800-\udfff]/u.test(v)))return ticket
  const key=decode(code)
  const pem=/^-----BEGIN CERTIFICATE-----([A-Za-z0-9+/=\r\n]+)-----END CERTIFICATE-----$/.exec(ca.trim())
  if(!pem||key.length!==32)return ticket
  const der=atob(pem[1])
  const cert=Array.from(der,c=>c.charCodeAt(0))
  const [tag,n,hi,lo]=cert
  const size=n<128?n+2:n===129?hi+3:n===130?hi*256+lo+4:0
  if(tag!==48||size!==cert.length||size<3||btoa(der)!==pem[1].replace(/\s/g,''))return ticket
  // JQR1, two length-prefixed names, endpoint, key and DER.
  return [74,81,82,49,...field(server),...field(host??''),...socket(addr),...key,...cert]
 }catch{return ticket}
}
