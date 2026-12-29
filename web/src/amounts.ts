// SPDX-License-Identifier: GPL-3.0-or-later
export function amount(bytes:string|number|bigint=0){
 const n=Number(bytes)
 if(n<1000)return whole.format(n)+' B'
 const unit=Math.min(6,Math.floor(Math.log10(n)/3))
 return (n/1000**unit).toLocaleString(undefined,{maximumFractionDigits:2})+' '+['B','kB','MB','GB','TB','PB','EB'][unit]
}
export const timestamp=(date:Date)=>date.toLocaleString(undefined,{dateStyle:'medium',timeStyle:'short'})
export const files=(n:number)=>whole.format(n)+(n===1?' file':' files')
const whole=new Intl.NumberFormat(undefined,{maximumFractionDigits:0})
export const fileRate=(n:number)=>n>0&&n<1?'<1':whole.format(n)
export const decimal=new Intl.NumberFormat(undefined,{minimumFractionDigits:2,maximumFractionDigits:2})
