<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
	import {layout, persist, reset} from './layout.svelte'
	import {folded,reserve} from './panes.svelte'
	let {field}:{field:'left'|'mid'}=$props()
	let start=0, initial=0
	function adjust(w:number) {
		const min=field==='left'?205:300
        const max=field==='left'?(document.querySelector('.desk')?.clientWidth??innerWidth)-reserve():540
		layout[field]=Math.max(min,Math.min(max,Math.round(w)))
		persist()
	}
</script>
<button class="split" aria-label={field==='left'?'Resize servers':'Resize repositories'}
	title="Drag to resize · Double click to reset" disabled={folded(field)||folded('mid')&&folded('right')||(field==='mid'&&folded('right'))}
	onpointerdown={e=>{start=e.clientX;initial=field==='left'?e.currentTarget.previousElementSibling?.getBoundingClientRect().width??layout.left:layout.mid;e.currentTarget.setPointerCapture(e.pointerId)}}
	onpointermove={e=>{if(e.currentTarget.hasPointerCapture(e.pointerId))adjust(initial+e.clientX-start)}}
	onkeydown={e=>{if(e.key==='ArrowLeft')adjust(layout[field]-12);if(e.key==='ArrowRight')adjust(layout[field]+12)}}
	ondblclick={()=>{const theme=layout.theme;reset();layout.theme=theme}}></button>
