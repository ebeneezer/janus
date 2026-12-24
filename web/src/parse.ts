// SPDX-License-Identifier: GPL-3.0-or-later
export function parse(data:FormData){
	const text=(key:string)=>String(data.get(key)??'').trim()
	const result:Record<string,number|string>={}
	for(const k of ['name','path','archive'])if(text(k))result[k]=text(k)
	if(text('kind'))result.kind=Number(text('kind'))
	for(const k of ['min','max']){
		if(!text(k))continue
		const value=Number(text(k))*1000**Number(text(k+'Unit'))
		if(!Number.isFinite(value)||value<0||value>Number.MAX_SAFE_INTEGER)
			throw new Error('Invalid size.')
		result[k]=k==='min'?Math.ceil(value):Math.floor(value)
	}
	for(const k of ['modified','until','saved','before']){
		if(!text(k))continue
		const t=new Date(text(k)+'T00:00:00')
		if(k==='until'||k==='before')t.setDate(t.getDate()+1)
		result[k]=t.getTime()
	}
	if(result.min>result.max||result.modified>=result.until||result.saved>=result.before)
		throw new Error('Check the size or date range.')
	return result
}
