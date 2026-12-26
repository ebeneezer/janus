// SPDX-License-Identifier: GPL-3.0-or-later
export type Repo = {
 erase?:string
 trashDays?:number
 metrics?:import('./peers').Metrics
	name:string
	schema_version:1
	location:string
	server?:string
	label?:string
	secret_ref?:string
	notes?:string
}
type RecordEntry = {name:string, value:Repo}
export type Client = {version:string, profile:'client', host:string|null}

export async function response(path:string, method="GET", value?:unknown, timeout=12000) {
	const r = await fetch('/api/' + path, {
		method, cache:'no-store', signal:AbortSignal.timeout(timeout),
		headers: value !== undefined ? {'Content-Type':'application/json'} : {},
		body: value !== undefined ? JSON.stringify(value) : undefined
	})
	if (!r.ok) {
		if(r.status===401&&r.headers.get("WWW-Authenticate")==="Janus")window.dispatchEvent(new Event("janus-pair"))
		if(r.status===409&&path==="client/https")throw Error("HTTPS settings changed. Reopen client settings.")
		if(r.status===409)throw Error("Task changed or removed. Refresh the task list.")
		const msg = await r.json().catch(() => null)
		throw new Error(msg?.error || 'Request failed (' + r.status + ')')
	}
	return r
}

export async function request<T>(path:string, method="GET", value?:unknown, timeout=12000):Promise<T> {
	const r=await response(path,method,value,timeout)
	return r.status === 204 ? undefined as T : r.json()
}

export async function repositories() {
	const list: Repo[] = []
	let cursor = ''
	for (;;) {
		const rows = await request<RecordEntry[]>('repos?limit=250' + cursor)
		list.push(...rows.map(e => e.value))
		if (rows.length < 250) return list
		cursor = '&after=' + encodeURIComponent(rows[rows.length-1].name)
	}
}

export function host(location: string):string {
	try {
		const url = new URL(location)
		return url.protocol === 'file:' ? 'Local' : url.host || 'Other'
	} catch { return 'Other' }
}
