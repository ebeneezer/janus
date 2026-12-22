// SPDX-License-Identifier: GPL-3.0-or-later
export const limits=[[0,59],[0,23],[1,31],[1,12],[0,7]]
export const headings=['Minutes','Hours','Day of month','Months','Weekdays']
const names=['Jan','Feb','Mar','Apr','May','Jun','Jul','Aug','Sep','Oct','Nov','Dec']
const week=['Sun','Mon','Tue','Wed','Thu','Fri','Sat','Sun']
export const label=(i:number,n:number)=>i===3?names[n-1]:i===4?week[n]:String(n).padStart(2,'0')
export function range(i:number){
	const [a,b]=limits[i]
	return i===4?[1,2,3,4,5,6,0]:Array.from({length:b-a+1},(_,j)=>j+a)
}
export const example='0 9 * * 1-5'
export function parseCron(expr:string){
	if(expr.length>512||/[^0-9 *,\/-]/.test(expr))return null
	const fields=expr.trim().split(/ +/)
	if(fields.length!==5)return null
	const result:number[][]=[]
	for(const [i,field] of fields.entries()){
		const [min,max]=limits[i]
		const set=new Set<number>()
		for(const part of field.split(',')){
			const m=part.match(/^(\*|(\d+)(?:-(\d+))?)(?:\/(\d+))?$/)
			if(!m||m[4]&&m[2]&&!m[3])return null
			const a=Number(m[2]??min),b=Number(m[3]??m[2]??max),step=Number(m[4]??1)
			if(a<min||a>b||b>max||step<1||step>max-min+1)return null
			for(let v=a;v<=b;v+=step)set.add(i===4?v%7:v)
		}
		result.push(field==='*'?[]:[...set])
	}
	return result
}
