<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
	import type {Draft} from './drafts.svelte'
	import {headings,parseCron,range,label} from './cron'
	import {describeField} from './cronText'
	import Shortcuts from './Shortcuts.svelte'
	import Editor from './Expression.svelte'
	import './cron.css'
	let {draft}:{draft:Draft}=$props()
	let field=$state(0),precise=$state(false)
	let values=$derived(parseCron(draft.expression))
	let on=$derived(values?.[field]??[])
	function set(ns:number[]){
		const fields=draft.expression.trim().split(/ +/)
		fields[field]=ns.sort((a,b)=>a-b).join(',')||'*'
		draft.expression=fields.join(' ')
	}
</script>
{#if values}
	<div class="units" role="group" aria-label="Time fields">
		{#each headings as title,i}
			<button type="button" aria-pressed={field===i} onclick={()=>field=i}>
				{title}<span>{describeField(i,values![i])}</span>
			</button>
		{/each}
	</div>
	<Shortcuts {field} {on} {set} bind:precise/>
	{#if field!==0||precise}
		<div class={'days custom f'+field} role="group" aria-label={headings[field]}>
			{#each range(field) as n}
				<button type="button" aria-pressed={on.includes(n)}
					onclick={()=>set(on.includes(n)?on.filter(v=>v!==n):[...on,n])}>
					{label(field,n)}
				</button>
			{/each}
		</div>
	{/if}
	{#if values[2].length&&values[4].length}<small>Matches either day of month or weekday.</small>{/if}
{/if}
<Editor {draft} valid={!!values}/>
