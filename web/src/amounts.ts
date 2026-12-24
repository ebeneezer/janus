// SPDX-License-Identifier: GPL-3.0-or-later
export function amount(bytes:string|number|bigint=0){
 const n=Number(bytes)
 if(n<1000)return n.toLocaleString(undefined,{maximumFractionDigits:0})+' B'
 const unit=Math.min(6,Math.floor(Math.log10(n)/3))
 return (n/1000**unit).toLocaleString(undefined,{maximumFractionDigits:2})+' '+['B','kB','MB','GB','TB','PB','EB'][unit]
}
export const timestamp=(date:Date)=>date.toLocaleString(undefined,{dateStyle:'medium',timeStyle:'short'})
export const files=(n:number)=>n.toLocaleString()+(n===1?' file':' files')
