// SPDX-License-Identifier: GPL-3.0-or-later
import {tree} from './servers.svelte'
import {request} from './api'
import {ui} from './state.svelte'

const defaults = {theme:'auto',left:265,mid:375}
export const layout = $state({...defaults})
export const reset = () => { Object.assign(layout,defaults); persist() }
const key = 'cfg/janus-workspace'
export async function loadLayout() {
	try {
		const saved = await request<typeof defaults|null>('client/workspace')
		if (!saved) return
		if (['auto','dark','light'].includes(saved.theme)) layout.theme = saved.theme
		if (saved.left>=205 && saved.left<=65535) layout.left = saved.left
		if (saved.mid>=300 && saved.mid<=540) layout.mid = saved.mid
	} catch(e) { ui.error=String(e) }
}
let timer:ReturnType<typeof setTimeout>
export function persist() {
	clearTimeout(timer)
	if(!tree.all.length)return
	timer = setTimeout(async()=>{
		try { await request(key,'PUT',{schema_version:1,...layout}) }
		catch(e) { ui.error='Layout could not be saved. '+String(e) }
	},250)
}
