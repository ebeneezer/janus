// SPDX-License-Identifier: GPL-3.0-or-later
import {tree} from './servers.svelte'
import {request} from './api'
import {ui} from './state.svelte'

const defaults = {theme:'auto',left:265,mid:375}
export const layout = $state({...defaults})
export const reset = () => { Object.assign(layout,defaults); persist() }
let revision=0
let timer:ReturnType<typeof setTimeout>
let saving=Promise.resolve()
export const flush=()=>saving

export async function loadLayout() {
	const before=revision
	try {
		const saved = await request<typeof defaults|null>('client/workspace')
		if (!saved || before!==revision || (ui.client?.android && revision)) return
		if (['auto','dark','light'].includes(saved.theme)) layout.theme = saved.theme
		if (saved.left>=205 && saved.left<=65535) layout.left = saved.left
		if (saved.mid>=300 && saved.mid<=540) layout.mid = saved.mid
	} catch(e) { ui.error=String(e) }
}
export function persist() {
	clearTimeout(timer)
	revision++
	const save=async()=>{
		try { await request('cfg/janus-workspace','PUT',{schema_version:1,...layout}) }
		catch(e) { ui.error='Layout could not be saved. '+String(e) }
	}
	if(ui.client?.android) saving=saving.then(save)
	else if(tree.all.length) timer=setTimeout(save,250)
}
