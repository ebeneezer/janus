// SPDX-License-Identifier: GPL-3.0-or-later
import { mount, unmount } from 'svelte'
import App from './App.svelte'
import Pair from './Pair.svelte'
import Entry from './Entry.svelte'
import { takeSetup, type Offer } from './setup'
import './palette.css'
import './layout.css'
import './controls.css'
import './cards.css'
import './responsive.css'
import './panes.css'
import './tasks.css'

const target=document.getElementById('app')!
let view:ReturnType<typeof mount>

function requestAccess(){pair()}

function pair(offer?:Offer){
	window.removeEventListener('janus-pair',requestAccess)
	if(view)void unmount(view)
	view=offer?mount(Pair,{target,props:{offer}}):mount(Entry,{target})
}

// Opening a new link on the current page may only change the fragment.
function setup(){
	const offer=takeSetup()
	if(offer)pair(offer)
	return !!offer
}

window.addEventListener('hashchange',setup)
if(!setup()){
	window.addEventListener('janus-pair',requestAccess)
	view=mount(App,{target})
}
