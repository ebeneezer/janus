// SPDX-License-Identifier: GPL-3.0-or-later
import type {Mark} from './catalog'

// A folder covers descendant paths only within the same origin.
// An explicit file version overrides the latest size inside its parent.
export function summary(values:Mark[]){
	const directories=new Set<string>()
	for(const {entry:e,version} of values)if(e.folder&&!version)directories.add(e.origin+':'+e.path)
	let files=0,folders=0,bytes=0n
	for(const {entry:e,version} of values){
		const prefix=e.origin+':'
		let covered=e.path!==''&&directories.has(prefix)
		for(let i=e.path.indexOf('/');!covered&&i>=0;i=e.path.indexOf('/',i+1)){
			covered=directories.has(prefix+e.path.slice(0,i))
		}
		const base=BigInt(e.bytes)
		const size=version?BigInt(version.size??'0'):base
		if(covered){
			if(version)bytes+=size-base
			continue
		}
		files+=version?1:e.files
		folders+=version?0:e.folders
		bytes+=size
	}
	return {files,folders,bytes}
}
