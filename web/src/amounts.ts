// SPDX-License-Identifier: GPL-3.0-or-later
export function amount(bytes:string){
 const n=Number(bytes)
 const unit=n?Math.max(0,Math.min(6,Math.floor(Math.log10(n)/3))):0
 return (n/1000**unit).toLocaleString(undefined,{maximumFractionDigits:2})+' '+['B','kB','MB','GB','TB','PB','EB'][unit]
}
export const timestamp=(date:Date)=>date.toLocaleString(undefined,{dateStyle:'medium',timeStyle:'short'})
export const files=(n:number)=>n.toLocaleString()+(n===1?' file':' files')
