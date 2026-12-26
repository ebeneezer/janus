// SPDX-License-Identifier: GPL-3.0-or-later
import Pair from './Pair.svelte'
import { mount, unmount } from 'svelte'
import App from './App.svelte'
import './palette.css'
import './layout.css'
import './controls.css'
import './cards.css'
import './responsive.css'

const target=document.getElementById("app")!
const app=mount(App,{target})
window.addEventListener("janus-pair",()=>{
	void unmount(app).then(()=>mount(Pair,{target}))
},{once:true})
import './panes.css'
import "./tasks.css"
