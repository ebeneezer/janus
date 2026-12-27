// SPDX-License-Identifier: GPL-3.0-or-later
import {encode} from 'uqr'
import {inviteBytes} from '../src/inviteBytes.ts'

const der=[48,130,1,128,...Array.from({length:384},(v,i)=>i%256)]
const ca='-----BEGIN CERTIFICATE-----\r\n'+btoa(String.fromCharCode(...der))+'\r\n-----END CERTIFICATE-----\r\n'
const key=der.slice(-32)
const bytes=(s:string)=>new TextEncoder().encode(s)
const base64=(b:number[])=>btoa(String.fromCharCode(...b)).replaceAll('+','-').replaceAll('/','_').replace(/=+$/,'')
const sample={server:'Bär',addr:'192.0.2.1:8443',ca,code:base64(key)}
const ticket=(extra:object)=>base64([...bytes(JSON.stringify({...sample,...extra}))])
const legacy=ticket({})
const options={border:4,ecc:'M'} as const
const compact=inviteBytes(legacy)
const size=(input:number[]|string)=>encode(input,options).size
if(size(compact)>=size(legacy))throw Error('Expected a smaller QR code')
const prefix=[...bytes('JQR1'),4,...bytes(sample.server)]
function check(actual:string|number[],expected:number[]){
 if(JSON.stringify(actual)!==JSON.stringify([...prefix,...expected,...key,...der]))throw Error('Wrong QR bytes')
}
check(compact,[0,4,192,0,2,1,32,251])
check(inviteBytes(ticket({addr:'[2001:db8::1]:443',host:'a.test'})),
 [6,...bytes('a.test'),6,32,1,13,184,...Array(11).fill(0),1,1,187])
check(inviteBytes(ticket({addr:'[::ffff:192.0.2.1]:65535'})),
 [0,6,...Array(10).fill(0),255,255,192,0,2,1,255,255])
for(const extra of [{ca:ca+ca},{code:base64(key.slice(1))},{host:''},{addr:'[fe80::1%3]:22'},
 {addr:'127.1:80'},{addr:'192.0.2.1:65536'},{server:'ä'.repeat(128)},{host:null},{other:'test'},
 {ca:ca.replace(btoa(String.fromCharCode(...der)),'MAMBYg==')},{code:sample.code+'='}]){
 const input=ticket(extra)
 if(inviteBytes(input)!==input)throw Error('Unsupported invitation changed')
}
